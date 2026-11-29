//! XML: ein einfacher Baum zum Lesen der .sbc- und .resx-Dateien und ein verlustfreier Baum
//! ([`lossless`]) für Blaupausen, die gelesen und wieder geschrieben werden.

pub mod lossless;
mod text;

pub use text::{decode as text_decode, read_text_file, Encoding};

use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;

/// Ein XML-Element mit Attributen (in Originalreihenfolge) und Kindern.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Element {
    pub name: String,
    pub attrs: Vec<(String, String)>,
    pub children: Vec<Node>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    Element(Element),
    Text(String),
}

#[derive(Debug, thiserror::Error)]
pub enum XmlError {
    #[error("XML-Fehler an Position {pos}: {msg}")]
    Syntax { pos: u64, msg: String },
    #[error("Datei enthält kein Wurzelelement")]
    NoRoot,
}

/// Liest ein ganzes Dokument und gibt das Wurzelelement zurück.
pub fn parse(source: &str) -> Result<Element, XmlError> {
    let mut reader = Reader::from_str(source);
    reader.config_mut().trim_text(true);
    let mut stack: Vec<Element> = Vec::new();
    let mut root: Option<Element> = None;

    let err = |reader: &Reader<&[u8]>, e: &dyn std::fmt::Display| XmlError::Syntax {
        pos: reader.buffer_position(),
        msg: e.to_string(),
    };

    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => stack.push(start_element(&e)),
            Ok(Event::Empty(e)) => {
                let el = start_element(&e);
                push_child(&mut stack, &mut root, el);
            }
            Ok(Event::End(_)) => {
                if let Some(el) = stack.pop() {
                    push_child(&mut stack, &mut root, el);
                }
            }
            Ok(Event::Text(t)) => {
                let s = match t.unescape() {
                    Ok(s) => s.into_owned(),
                    // Kaputte Entities nicht als Fehler werten, Rohtext behalten
                    Err(_) => String::from_utf8_lossy(&t).into_owned(),
                };
                if let Some(top) = stack.last_mut() {
                    top.children.push(Node::Text(s));
                }
            }
            Ok(Event::CData(c)) => {
                if let Some(top) = stack.last_mut() {
                    top.children.push(Node::Text(String::from_utf8_lossy(&c).into_owned()));
                }
            }
            Ok(Event::Eof) => break,
            Ok(_) => {} // Deklaration, Kommentare, PI, DocType
            Err(e) => return Err(err(&reader, &e)),
        }
    }
    // Nicht geschlossene Elemente (kaputte Mod-Dateien) trotzdem einsammeln
    while let Some(el) = stack.pop() {
        push_child(&mut stack, &mut root, el);
    }
    root.ok_or(XmlError::NoRoot)
}

/// Namen der Kind-Elemente des Wurzelelements, ohne deren Inhalt zu lesen (schnelle Vorprüfung).
pub fn root_child_names(source: &str) -> Vec<String> {
    let mut reader = Reader::from_str(source);
    let mut names = Vec::new();
    let mut depth = 0usize;
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                if depth == 1 {
                    names.push(String::from_utf8_lossy(e.name().as_ref()).into_owned());
                    let end = e.to_end().into_owned();
                    if reader.read_to_end(end.name()).is_err() {
                        break;
                    }
                } else {
                    depth += 1;
                }
            }
            Ok(Event::Empty(e)) if depth == 1 => {
                names.push(String::from_utf8_lossy(e.name().as_ref()).into_owned());
            }
            Ok(Event::End(_)) => depth = depth.saturating_sub(1),
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }
    names
}

fn start_element(e: &BytesStart) -> Element {
    let name = String::from_utf8_lossy(e.name().as_ref()).into_owned();
    let attrs = e
        .attributes()
        .with_checks(false)
        .filter_map(|a| a.ok())
        .map(|a| {
            let key = String::from_utf8_lossy(a.key.as_ref()).into_owned();
            let value = match a.unescape_value() {
                Ok(v) => v.into_owned(),
                Err(_) => String::from_utf8_lossy(&a.value).into_owned(),
            };
            (key, value)
        })
        .collect();
    Element { name, attrs, children: Vec::new() }
}

fn push_child(stack: &mut [Element], root: &mut Option<Element>, el: Element) {
    match stack.last_mut() {
        Some(parent) => parent.children.push(Node::Element(el)),
        None => {
            if root.is_none() {
                *root = Some(el);
            }
        }
    }
}

impl Element {
    /// Alle Kind-Elemente.
    pub fn elements(&self) -> impl Iterator<Item = &Element> {
        self.children.iter().filter_map(|n| match n {
            Node::Element(e) => Some(e),
            Node::Text(_) => None,
        })
    }

    /// Kind-Elemente mit diesem Namen.
    pub fn children_named<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Element> + 'a {
        self.elements().filter(move |e| e.name == name)
    }

    /// Erstes Kind-Element mit diesem Namen.
    pub fn child(&self, name: &str) -> Option<&Element> {
        self.elements().find(|e| e.name == name)
    }

    /// Pfad aus Kind-Namen, z. B. `["Id", "SubtypeId"]`.
    pub fn path(&self, names: &[&str]) -> Option<&Element> {
        let mut cur = self;
        for n in names {
            cur = cur.child(n)?;
        }
        Some(cur)
    }

    /// Zusammengesetzter Text des Elements (ohne Kind-Elemente), getrimmt.
    pub fn text(&self) -> String {
        let mut s = String::new();
        for n in &self.children {
            if let Node::Text(t) = n {
                s.push_str(t);
            }
        }
        s.trim().to_string()
    }

    /// Text eines Kind-Elements, leer → `None`.
    pub fn child_text(&self, name: &str) -> Option<String> {
        self.child(name).map(|c| c.text()).filter(|t| !t.is_empty())
    }

    /// Kind-Text als Zahl. Spieldateien nutzen immer den Punkt als Dezimaltrenner.
    pub fn child_f64(&self, name: &str) -> Option<f64> {
        self.child_text(name).and_then(|t| parse_f64(&t))
    }

    pub fn child_bool(&self, name: &str) -> Option<bool> {
        self.child_text(name).and_then(|t| parse_bool(&t))
    }

    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
    }

    pub fn attr_f64(&self, name: &str) -> Option<f64> {
        self.attr(name).and_then(parse_f64)
    }

    /// `xsi:type`-Attribut (Präfix kann in Mods abweichen, daher nur auf `:type` prüfen).
    pub fn xsi_type(&self) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(k, _)| k == "xsi:type" || k.ends_with(":type"))
            .map(|(_, v)| v.as_str())
    }

    /// Hat das Element nur Text und keine Kind-Elemente?
    pub fn is_leaf(&self) -> bool {
        self.elements().next().is_none()
    }
}

pub fn parse_f64(s: &str) -> Option<f64> {
    s.trim().parse::<f64>().ok().filter(|v| v.is_finite())
}

pub fn parse_bool(s: &str) -> Option<bool> {
    match s.trim().to_ascii_lowercase().as_str() {
        "true" | "1" => Some(true),
        "false" | "0" => Some(false),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn liest_elemente_attribute_und_text() {
        let doc = parse(
            r#"<?xml version="1.0"?>
            <Definitions xmlns:xsi="x">
              <Definition xsi:type="PlanetGeneratorDefinition"> <!-- Kommentar -->
                <Id><TypeId>PlanetGeneratorDefinition</TypeId><SubtypeId>Test</SubtypeId></Id>
                <HillParams Min = "-0.01" Max ="0.12"/>
                <Name>A &amp; B</Name>
              </Definition>
            </Definitions>"#,
        )
        .unwrap();
        let def = doc.child("Definition").unwrap();
        assert_eq!(def.xsi_type(), Some("PlanetGeneratorDefinition"));
        assert_eq!(def.path(&["Id", "SubtypeId"]).unwrap().text(), "Test");
        let hp = def.child("HillParams").unwrap();
        assert_eq!(hp.attr_f64("Min"), Some(-0.01));
        assert_eq!(hp.attr_f64("Max"), Some(0.12));
        assert_eq!(def.child_text("Name").as_deref(), Some("A & B"));
    }

    #[test]
    fn wurzel_kinder_ohne_inhalt() {
        let names = root_child_names(r#"<?xml version="1.0"?><Definitions><Prefabs><Prefab><CubeBlocks><X/></CubeBlocks></Prefab></Prefabs><CubeBlocks/></Definitions>"#);
        assert_eq!(names, ["Prefabs", "CubeBlocks"]);
    }

    #[test]
    fn nicht_geschlossene_elemente_brechen_nicht_ab() {
        let doc = parse("<A><B>1</B><C>").unwrap();
        assert_eq!(doc.name, "A");
        assert_eq!(doc.child_text("B").as_deref(), Some("1"));
    }
}
