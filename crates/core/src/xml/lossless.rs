//! Verlustfreier XML-Baum für Blaupausen.
//!
//! Jeder Knoten merkt sich seinen Originaltext als Ausschnitt der Datei (Start-Tag, End-Tag, Text,
//! Kommentar …). Beim Schreiben werden unveränderte Knoten Byte für Byte übernommen, auch Leerraum,
//! Zeilenenden (CRLF/LF gemischt), Attribut-Reihenfolge und Knoten, die das Programm nicht kennt.
//! Nur geänderte Knoten werden neu erzeugt.

use super::text::Encoding;
use quick_xml::escape::{escape, unescape};
use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;

/// Originaltext: Ausschnitt der Quelle oder neu erzeugter Text. Serialisierbar für den Arbeitsstand (Undo-Verlauf
/// über App-Neustarts); Ausschnitte gelten nur zusammen mit derselben Quelle.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
enum Raw {
    Span(usize, usize),
    Owned(String),
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LElement {
    pub name: String,
    /// Attribute in Originalreihenfolge (Werte entschlüsselt)
    pub attrs: Vec<(String, String)>,
    start: Raw,
    /// `None` = leeres Element `<X/>`
    end: Option<Raw>,
    pub children: Vec<LNode>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum LNode {
    Element(LElement),
    /// Text inkl. Leerraum (roh, mit Entities)
    Text(RawText),
    /// Kommentar, Deklaration, CDATA, PI, DocType – unverändert
    Other(RawText),
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RawText(Raw);

#[derive(Debug, Clone)]
pub struct LDoc {
    src: String,
    encoding: Encoding,
    /// Knoten auf oberster Ebene (Deklaration, Leerraum, Wurzel …)
    pub nodes: Vec<LNode>,
}

#[derive(Debug, thiserror::Error)]
pub enum LosslessError {
    #[error("XML-Fehler an Position {pos}: {msg}")]
    Syntax { pos: u64, msg: String },
    #[error("Datei enthält kein Wurzelelement")]
    NoRoot,
}

impl LDoc {
    /// Liest Bytes (UTF-8 mit/ohne BOM oder UTF-16 mit BOM).
    pub fn parse_bytes(bytes: &[u8]) -> Result<Self, LosslessError> {
        let (src, encoding) = super::text::decode_with_encoding(bytes);
        Self::parse_with(src, encoding)
    }

    fn parse_with(src: String, encoding: Encoding) -> Result<Self, LosslessError> {
        let mut nodes = Vec::new();
        {
            let mut reader = Reader::from_str(&src);
            reader.config_mut().trim_text(false);
            let mut stack: Vec<LElement> = Vec::new();
            loop {
                let p0 = reader.buffer_position() as usize;
                let ev = reader.read_event().map_err(|e| LosslessError::Syntax {
                    pos: reader.buffer_position(),
                    msg: e.to_string(),
                })?;
                let p1 = reader.buffer_position() as usize;
                let raw = Raw::Span(p0, p1);
                let node = match ev {
                    Event::Start(e) => {
                        stack.push(element(&e, raw, Some(Raw::Owned(String::new()))));
                        continue;
                    }
                    Event::End(_) => {
                        let Some(mut el) = stack.pop() else { continue };
                        el.end = Some(raw);
                        LNode::Element(el)
                    }
                    Event::Empty(e) => LNode::Element(element(&e, raw, None)),
                    Event::Text(_) => LNode::Text(RawText(raw)),
                    Event::Eof => break,
                    _ => LNode::Other(RawText(raw)),
                };
                match stack.last_mut() {
                    Some(parent) => parent.children.push(node),
                    None => nodes.push(node),
                }
            }
            if !stack.is_empty() {
                return Err(LosslessError::Syntax { pos: src.len() as u64, msg: "Element nicht geschlossen".into() });
            }
        }
        let doc = Self { src, encoding, nodes };
        if doc.root().is_none() {
            return Err(LosslessError::NoRoot);
        }
        Ok(doc)
    }

    pub fn root(&self) -> Option<&LElement> {
        self.nodes.iter().find_map(|n| match n {
            LNode::Element(e) => Some(e),
            _ => None,
        })
    }

    pub fn root_mut(&mut self) -> Option<&mut LElement> {
        self.nodes.iter_mut().find_map(|n| match n {
            LNode::Element(e) => Some(e),
            _ => None,
        })
    }

    /// Die eingelesene Quelle in ihrer Kodierung (Grundlage für den gespeicherten Arbeitsstand).
    pub fn source_bytes(&self) -> Vec<u8> {
        super::text::encode(&self.src, self.encoding)
    }

    /// Schreibt das Dokument in der ursprünglichen Kodierung.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = String::with_capacity(self.src.len());
        for n in &self.nodes {
            self.write_node(n, &mut out);
        }
        super::text::encode(&out, self.encoding)
    }

    fn raw<'a>(&'a self, r: &'a Raw) -> &'a str {
        match r {
            Raw::Span(a, b) => &self.src[*a..*b],
            Raw::Owned(s) => s,
        }
    }

    fn write_node(&self, n: &LNode, out: &mut String) {
        match n {
            LNode::Element(e) => {
                out.push_str(self.raw(&e.start));
                for c in &e.children {
                    self.write_node(c, out);
                }
                if let Some(end) = &e.end {
                    out.push_str(self.raw(end));
                }
            }
            LNode::Text(t) | LNode::Other(t) => out.push_str(self.raw(&t.0)),
        }
    }

    /// Entschlüsselter Text eines Elements (nur direkte Textknoten), getrimmt.
    pub fn text(&self, el: &LElement) -> String {
        let mut s = String::new();
        for c in &el.children {
            if let LNode::Text(t) = c {
                let raw = self.raw(&t.0);
                match unescape(raw) {
                    Ok(u) => s.push_str(&u),
                    Err(_) => s.push_str(raw),
                }
            }
        }
        s.trim().to_string()
    }

    /// Entschlüsselter Text ohne Kürzen; Zeilenenden wie beim XML-Lesen zu `\n` (für Skripte, Custom Data).
    pub fn text_exact(&self, el: &LElement) -> String {
        let mut s = String::new();
        for c in &el.children {
            if let LNode::Text(t) = c {
                let raw = self.raw(&t.0);
                match unescape(raw) {
                    Ok(u) => s.push_str(&u),
                    Err(_) => s.push_str(raw),
                }
            }
        }
        s.replace("\r\n", "\n")
    }

    pub fn child_text(&self, el: &LElement, name: &str) -> Option<String> {
        el.child(name).map(|c| self.text(c)).filter(|t| !t.is_empty())
    }

    /// Roher Text eines Text-/Sonstiges-Knotens (z. B. Einrückung vor einem Element).
    pub fn raw_text<'a>(&'a self, n: &'a LNode) -> Option<&'a str> {
        match n {
            LNode::Text(t) | LNode::Other(t) => Some(self.raw(&t.0)),
            LNode::Element(_) => None,
        }
    }

    /// Ein Element unverändert als Text (z. B. um eine Liste mit vorhandenen Einträgen neu aufzubauen).
    pub fn element_string(&self, el: &LElement) -> String {
        let mut out = String::new();
        self.write_node(&LNode::Element(el.clone()), &mut out);
        out
    }

    /// Kopie eines Elements, die nicht mehr auf diese Datei verweist (für die Zwischenablage).
    pub fn to_owned_element(&self, el: &LElement) -> LElement {
        LElement {
            name: el.name.clone(),
            attrs: el.attrs.clone(),
            start: Raw::Owned(self.raw(&el.start).to_string()),
            end: el.end.as_ref().map(|e| Raw::Owned(self.raw(e).to_string())),
            children: el.children.iter().map(|c| self.to_owned_node(c)).collect(),
        }
    }

    fn to_owned_node(&self, n: &LNode) -> LNode {
        match n {
            LNode::Element(e) => LNode::Element(self.to_owned_element(e)),
            LNode::Text(t) => LNode::Text(RawText(Raw::Owned(self.raw(&t.0).to_string()))),
            LNode::Other(t) => LNode::Other(RawText(Raw::Owned(self.raw(&t.0).to_string()))),
        }
    }

    /// Zeilenende der Datei (CRLF, wenn es vorkommt, sonst LF) – für neu erzeugte Knoten.
    pub fn line_ending(&self) -> &'static str {
        if self.src.contains("\r\n") {
            "\r\n"
        } else {
            "\n"
        }
    }
}

impl LNode {
    /// Neuer Textknoten (Leerraum oder bereits maskierter Text).
    pub fn raw_text(s: impl Into<String>) -> Self {
        LNode::Text(RawText(Raw::Owned(s.into())))
    }

    pub fn as_element(&self) -> Option<&LElement> {
        match self {
            LNode::Element(e) => Some(e),
            _ => None,
        }
    }

    pub fn as_element_mut(&mut self) -> Option<&mut LElement> {
        match self {
            LNode::Element(e) => Some(e),
            _ => None,
        }
    }
}

/// Element aus einem XML-Schnipsel bauen (alle Teile als eigener Text, unabhängig von einer Datei).
pub fn element_from_snippet(snippet: &str) -> Result<LElement, LosslessError> {
    let doc = LDoc::parse_bytes(snippet.as_bytes())?;
    let root = doc.root().ok_or(LosslessError::NoRoot)?;
    Ok(doc.to_owned_element(root))
}

fn element(e: &BytesStart, start: Raw, end: Option<Raw>) -> LElement {
    let name = String::from_utf8_lossy(e.name().as_ref()).into_owned();
    let attrs = e
        .attributes()
        .with_checks(false)
        .filter_map(|a| a.ok())
        .map(|a| {
            let key = String::from_utf8_lossy(a.key.as_ref()).into_owned();
            let value = a
                .unescape_value()
                .map(|v| v.into_owned())
                .unwrap_or_else(|_| String::from_utf8_lossy(&a.value).into_owned());
            (key, value)
        })
        .collect();
    LElement { name, attrs, start, end, children: Vec::new() }
}

impl LElement {
    pub fn elements(&self) -> impl Iterator<Item = &LElement> {
        self.children.iter().filter_map(|n| match n {
            LNode::Element(e) => Some(e),
            _ => None,
        })
    }

    pub fn children_named<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a LElement> + 'a {
        self.elements().filter(move |e| e.name == name)
    }

    pub fn child(&self, name: &str) -> Option<&LElement> {
        self.elements().find(|e| e.name == name)
    }

    pub fn path(&self, names: &[&str]) -> Option<&LElement> {
        let mut cur = self;
        for n in names {
            cur = cur.child(n)?;
        }
        Some(cur)
    }

    /// Kind-Element über seinen Index unter allen Kindknoten (für gespeicherte Pfade).
    pub fn child_at_mut(&mut self, index: usize) -> Option<&mut LElement> {
        match self.children.get_mut(index) {
            Some(LNode::Element(e)) => Some(e),
            _ => None,
        }
    }

    /// Position (unter allen Kindknoten) des ersten Kind-Elements mit diesem Namen.
    pub fn child_index(&self, name: &str) -> Option<usize> {
        self.children.iter().position(|n| matches!(n, LNode::Element(e) if e.name == name))
    }

    pub fn child_mut(&mut self, name: &str) -> Option<&mut LElement> {
        self.children.iter_mut().find_map(|n| match n {
            LNode::Element(e) if e.name == name => Some(e),
            _ => None,
        })
    }

    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
    }

    pub fn xsi_type(&self) -> Option<&str> {
        self.attrs.iter().find(|(k, _)| k == "xsi:type" || k.ends_with(":type")).map(|(_, v)| v.as_str())
    }

    /// Setzt ein Attribut (neu oder geändert). Das Start-Tag wird neu erzeugt.
    pub fn set_attr(&mut self, name: &str, value: &str) {
        match self.attrs.iter_mut().find(|(k, _)| k == name) {
            Some((_, v)) => *v = value.to_string(),
            None => self.attrs.push((name.to_string(), value.to_string())),
        }
        self.rebuild_start();
    }

    /// Ersetzt den Inhalt durch Text. Aus `<X/>` wird `<X>…</X>`.
    pub fn set_text(&mut self, text: &str) {
        self.children = vec![LNode::Text(RawText(Raw::Owned(escape(text).into_owned())))];
        if self.end.is_none() {
            self.end = Some(Raw::Owned(format!("</{}>", self.name)));
            self.rebuild_start();
        }
    }

    fn rebuild_start(&mut self) {
        let mut s = format!("<{}", self.name);
        for (k, v) in &self.attrs {
            s.push_str(&format!(" {k}=\"{}\"", escape(v.as_str())));
        }
        s.push_str(if self.end.is_some() { ">" } else { " />" });
        self.start = Raw::Owned(s);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "<?xml version=\"1.0\"?>\r\n<Definitions xmlns:xsi=\"x\">\r\n  <!-- Kommentar -->\r\n  <A  b = \"1\"   c='2'>Text &amp; mehr</A>\n  <Leer />\r\n  <CData><![CDATA[<roh>]]></CData>\r\n</Definitions>";

    #[test]
    fn unveraendert_byte_gleich() {
        let doc = LDoc::parse_bytes(SAMPLE.as_bytes()).unwrap();
        assert_eq!(doc.to_bytes(), SAMPLE.as_bytes());
        let a = doc.root().unwrap().child("A").unwrap();
        assert_eq!(doc.text(a), "Text & mehr");
        assert_eq!(a.attr("c"), Some("2"));
    }

    #[test]
    fn aenderung_betrifft_nur_den_knoten() {
        let mut doc = LDoc::parse_bytes(SAMPLE.as_bytes()).unwrap();
        doc.root_mut().unwrap().child_mut("A").unwrap().set_text("Neu <1>");
        doc.root_mut().unwrap().child_mut("Leer").unwrap().set_attr("x", "a\"b");
        let out = String::from_utf8(doc.to_bytes()).unwrap();
        assert!(out.contains("<A  b = \"1\"   c='2'>Neu &lt;1&gt;</A>\n"));
        assert!(out.contains("<Leer x=\"a&quot;b\" />\r\n"));
        assert!(out.contains("<!-- Kommentar -->"));
        assert!(out.starts_with("<?xml version=\"1.0\"?>\r\n"));
    }

    #[test]
    fn schnipsel_und_eigene_kopie() {
        let el = element_from_snippet("<B x=\"1\">\n  <C>2</C>\n</B>").unwrap();
        let doc = LDoc::parse_bytes(SAMPLE.as_bytes()).unwrap();
        assert_eq!(el.attr("x"), Some("1"));
        assert_eq!(doc.text(el.child("C").unwrap()), "2");
        let copy = doc.to_owned_element(doc.root().unwrap().child("A").unwrap());
        let other = LDoc::parse_bytes(b"<x/>").unwrap();
        assert_eq!(other.text(&copy), "Text & mehr");
    }

    #[test]
    fn bom_bleibt_erhalten() {
        let mut bytes = vec![0xEF, 0xBB, 0xBF];
        bytes.extend_from_slice(b"<a>x</a>");
        let doc = LDoc::parse_bytes(&bytes).unwrap();
        assert_eq!(doc.to_bytes(), bytes);
    }
}
