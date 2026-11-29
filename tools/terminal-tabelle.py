"""Terminal-Einstellungen aus den IL-Texten der Spiel-DLLs ableiten (Phase 17).

Aufruf: terminal-tabelle.py <IL-Ordner> <Ausgabe terminal.json> [<Zusatz-JSON>]

Schritte (Fundstellen und Begründung in docs/analyse/terminal-quellen.md):
1. Je Klasse mit `CreateTerminalControls` die Steuerelemente (Art, Kennung, Beschriftung, Getter, Grenzen, Standard,
   Listeneinträge).
2. Getter → Eigenschaft/internes Feld → Feld des ObjectBuilders aus `GetObjectBuilderCubeBlock` (auch Basisklassen).
3. Nur sichere 1:1-Einträge (keine Rechnung, kein Vektor-Bestandteil, Name passt) kommen automatisch in die Tabelle;
   von Hand geprüfte Einträge (Umrechnung, Vektor-Bestandteil …) kommen aus der Zusatz-Datei.
4. Standardwerte aus den ObjectBuilder-Konstruktoren, Vererbung und Feldreihenfolge aus den Klassen-Deklarationen.
Die Ausgabe ist eine reine Datentabelle mit Fundstelle je Eintrag (CLAUDE.md, Marcel 29.11.2026).
"""
import collections
import json
import re
import sys

IL, OUT = sys.argv[1], sys.argv[2]
EXTRA = sys.argv[3] if len(sys.argv) > 3 else None
GAME = [f"{IL}/Sandbox.Game.il", f"{IL}/SE.Game.il"]
src = {f: open(f, encoding="utf-8", errors="replace").read().split("\n") for f in GAME}


def clean(line):
    return re.sub(r"\[[A-Za-z.]+\]", "", re.sub(r"^\s*IL_[0-9a-f]+:\s*", "", line)).strip()


# ---------- Klassen und Methoden ----------
CLS = {}  # kurzer Name -> (Datei, Start, Ende, Basisklasse)
for f, lines in src.items():
    stack = []
    for i, l in enumerate(lines):
        if re.match(r"\s*\.class ", l):
            name = l.strip().split()[-1].strip("'")
            ext = None
            if i + 1 < len(lines):
                e = re.search(r"extends (\S+)", lines[i + 1])
                if e:
                    ext = e.group(1).split(".")[-1].split("`")[0]
            stack.append((name, i, ext))
            continue
        m = re.search(r"\} // end of class (\S+)", l)
        if m and stack:
            name, start, ext = stack.pop()
            full = m.group(1)
            if "/" not in full:
                CLS.setdefault(full.split(".")[-1], (f, start, i, ext))


def method_in(cls, name):
    """Methode `name` im Block der Klasse `cls` (auch in verschachtelten Lambda-Klassen)."""
    if cls not in CLS:
        return []
    f, a, b, _ = CLS[cls]
    lines = src[f]
    start = None
    for i in range(a, b):
        if ".method" in lines[i]:
            start = i
        if "end of method" in lines[i] and re.search(r"::'?" + re.escape(name) + r"'?$", lines[i].strip()):
            return [clean(x) for x in lines[start:i + 1]]
    return []


def base_chain(cls):
    out = []
    while cls in CLS and cls not in out:
        out.append(cls)
        cls = CLS[cls][3]
    return out


# ---------- 1. Steuerelemente ----------
KIND = re.compile(r"newobj instance void class [\w.]*\.(MyTerminalControl(?:OnOffSwitch|Slider|Checkbox|Combobox|Color|Textbox|Listbox|Button|Label|Separator|SearchBox|ToggleButton))`\d<[^>]*>::'\.ctor'\((?:string)?")
TEXT = re.compile(r"ldsfld valuetype VRage\.Utils\.MyStringId [\w.]*::(\w+)")
LAMBDA = re.compile(r"ldftn .*?([\w.]+(?:/'<>c(?:__DisplayClass[\w_]+)?')?)::'?(<[\w]+>b__[\w]+|[\w]+)'?\(")


def controls(cls):
    out, texts, lambdas, cur, pending = [], [], [], None, None
    for l in method_in(cls, "CreateTerminalControls"):
        m = re.match(r'ldstr "(.*)"', l)
        if m:
            pending, texts = m.group(1), []
        t = TEXT.search(l)
        if t:
            texts.append(t.group(1))
        lm = LAMBDA.search(l)
        if lm:
            lambdas.append(lm.group(2))
        k = KIND.search(l)
        if k:
            cur = {"kind": k.group(1).replace("MyTerminalControl", ""), "id": pending, "title": texts[0] if texts else None,
                   "getter": None, "limits": None, "default": None, "content": None, "consts": []}
            out.append(cur)
            texts, lambdas = [], []
            continue
        if cur is None:
            continue
        c = re.match(r"ldc\.r4 (-?[0-9.eE+-]+)$", l)
        if c:
            cur["consts"].append(float(c.group(1)))
        if "::set_Getter" in l and lambdas:
            cur["getter"] = lambdas[-1]
        if ("::SetLimits" in l or "::SetLogLimits" in l or "::SetDualLogLimits" in l) and cur["limits"] is None:
            cur["limits"] = lambdas[-2:] if len(lambdas) >= 2 else []
        if "::set_DefaultValue" in l:
            cur["default"] = cur["consts"][-1] if cur["consts"] else None
        if ("::set_ComboBoxContent" in l or "::ComboBoxContent" in l) and lambdas:
            cur["content"] = lambdas[-1]
        if "AddControl" in l:
            texts, lambdas = [], []
    return out


# ---------- 2. Zuordnung zum ObjectBuilder ----------
FIELD = re.compile(r"ldfld .*?(\w+)::(\w+)\s*$")
GETTER = re.compile(r"call(?:virt)? instance .*? (?:class )?[\w.]*?(\w+)::get_(\w+)\(\)")
COMP = re.compile(r"ldfld float32 VRageMath\.Vector3\w*::([XYZ])")
CONV = re.compile(r"^(neg|mul|div|add|sub|ceq|not)\b|Math::Round|Math::Floor|MathHelper::ToDegrees|MathHelper::ToRadians")


def converts(lines):
    return any(CONV.search(l) for l in lines)


def source_of(lines, chain):
    comp, found = None, None
    for l in lines:
        c = COMP.search(l)
        if c and found:
            comp = comp or c.group(1)
        g = GETTER.search(l)
        if g and g.group(1) in chain and not found:
            found = ("prop", g.group(2))
        fm = FIELD.search(l)
        if fm and fm.group(1) in chain and not found:
            found = ("field", fm.group(2))
    return found, comp


def backing(chain, kind, name, depth=0):
    """Eigenschaft auf ihr internes Feld zurückführen: (Feld, Komponente, umgerechnet)"""
    if kind == "field" or depth > 4:
        return name, None, False
    for c in chain:
        b = method_in(c, "get_" + name)
        if b:
            s2, comp = source_of(b, chain)
            conv = converts(b)
            if s2 and s2[0] == "field":
                return s2[1], comp, conv
            if s2 and s2[0] == "prop" and s2[1] != name:
                f, c2, cv = backing(chain, "prop", s2[1], depth + 1)
                return f, comp or c2, conv or cv
    return name, None, False


def ob_map(chain):
    out = {}
    for c in chain:
        last, seg = None, []
        for l in method_in(c, "GetObjectBuilderCubeBlock"):
            seg.append(l)
            g = GETTER.search(l)
            if g and g.group(1) in chain:
                last, seg = ("prop", g.group(2)), []
            fm = FIELD.search(l)
            if fm and fm.group(1) in chain and not l.startswith("ldflda"):
                last, seg = ("field", fm.group(2)), []
            st = re.match(r"stfld (.*?) ([\w.]+)::(\w+)$", l)
            if st and "MyObjectBuilder" in st.group(2) and last:
                val = (st.group(2).split(".")[-1], st.group(3), st.group(1), converts(seg[:-1]))
                # zuerst der exakte Name (Eigenschaft/Feld), dann das interne Feld dahinter
                out.setdefault(last, val)
                f, comp, conv = backing(chain, *last)
                out.setdefault(("backing", f), (*val[:3], val[3] or conv))
                last = None
    return out


DEFF = re.compile(r"ldfld (?:float32|int32|float64) [\w.]*?(\w+Definition\w*)::(\w+)")


def limit_value(cls, lam):
    b = method_in(cls, lam)
    d = [m for m in (DEFF.search(l) for l in b) if m]
    if d:
        return {"def": d[-1].group(2)}
    c = [m for m in (re.match(r"ldc\.(?:r4|r8|i4(?:\.s)?) (-?[0-9.eE+-]+)$", l) for l in b) if m]
    if c:
        return {"value": float(c[-1].group(1))}
    s = [m for m in (re.match(r"ldc\.i4\.(m1|[0-8])$", l) for l in b) if m]
    if s:
        return {"value": -1.0 if s[-1].group(1) == "m1" else float(s[-1].group(1))}
    return None


def combo_items(cls, lam):
    items, key = [], None
    for l in method_in(cls, lam):
        k = re.match(r"ldc\.i[48](?:\.s)? (-?\d+)$", l) or re.match(r"ldc\.i4\.(m1|[0-8])$", l)
        if k:
            key = -1 if k.group(1) == "m1" else int(k.group(1))
        t = TEXT.search(l)
        if t and key is not None:
            items.append([key, t.group(1)])
            key = None
    return items


def norm(n):
    n = re.sub(r"^m_", "", n or "").lower()
    for w in ("enabled", "is", "use", "get", "set"):
        n = n.replace(w, "")
    return n


SKIP_IDS = {"Shoot", "CustomName", "Name", "HudText"}
SKIP_FIELDS = {"SelectedMission", "SelectedEvent", "BindedCamera", "SelectedAttackPattern", "IsShootingFromTerminal", "CustomName", "IsArmed"}
TYPES = {"bool": "bool", "float32": "float", "float64": "float", "int32": "int", "int64": "int", "string": "string"}

auto, review = collections.defaultdict(list), []
classes = sorted({c for c in CLS if method_in(c, "CreateTerminalControls")})
for cls in classes:
    chain = base_chain(cls)
    obm = ob_map(chain)
    for x in controls(cls):
        if x["kind"] in ("Button", "Separator", "Label") or not x["getter"]:
            continue
        g = method_in(cls, x["getter"])
        s, comp = source_of(g, chain)
        if not s:
            continue
        ob = obm.get((s[0], s[1]))
        conv, c2 = False, None
        if not ob:
            f, c2, conv = backing(chain, s[0], s[1])
            ob = obm.get(("backing", f))
        if not ob:
            continue
        obt, field, ftype = ob[0], ob[1], ob[2]
        comp = comp or c2
        similar = any(n and (n in norm(field) or norm(field) in n) for n in (norm(s[1]), norm(x["id"])))
        sure = not (conv or ob[3] or converts(g) or comp) and similar
        t = ftype.replace("valuetype ", "").replace("System.Nullable`1<", "").rstrip(">")
        items = combo_items(cls, x["content"]) if x["content"] else []
        kind = TYPES.get(t) or ("enum" if items else None)
        e = {"field": field, "type": kind, "control": x["kind"], "title": x["title"], "source": f"{cls}.CreateTerminalControls \"{x['id']}\""}
        if x["kind"] == "Slider" and x["limits"] and len(x["limits"]) == 2:
            lo, hi = limit_value(cls, x["limits"][0]), limit_value(cls, x["limits"][1])
            if lo: e["min"] = lo
            if hi: e["max"] = hi
        if items:
            e["items"] = items
        key = obt.replace("MyObjectBuilder_", "")
        if sure and kind and x["id"] not in SKIP_IDS and field not in SKIP_FIELDS and x["kind"] not in ("Color", "Listbox", "Textbox"):
            if not any(y["field"] == field for y in auto[key]):
                auto[key].append(e)
        else:
            review.append({**e, "obType": key, "component": comp, "converted": bool(conv or ob[3] or converts(g)), "nameMatches": similar})

# ---------- 4. Standardwerte, Vererbung, Reihenfolge ----------
obl = [open(f"{IL}/{n}.il", encoding="utf-8", errors="replace").read().split("\n") for n in ("OB", "VRage.Game")]
defaults = collections.defaultdict(dict)
parents, order = {}, {}
for lines in obl:
    in_ctor, last, cur = False, None, None
    for i, l in enumerate(lines):
        m = re.search(r"^  \.class .*? (MyObjectBuilder_\w+)\s*$", l)
        if m:
            cur = m.group(1).replace("MyObjectBuilder_", "")
            order.setdefault(cur, [])
            e = re.search(r"extends [\w.\[\]]*?(MyObjectBuilder_\w+)", lines[i + 1]) if i + 1 < len(lines) else None
            if e:
                parents[cur] = e.group(1).replace("MyObjectBuilder_", "")
            continue
        if cur and re.match(r"^  \} // end of class", l):
            cur = None
            continue
        fd = re.match(r"^    \.field\s+public\s+(?!static)(?:\S+\s+)*?(\w+)\s*$", l)
        if cur and fd:
            order[cur].append(fd.group(1))
        if "'.ctor' ()" in l:
            in_ctor, last = True, None
            continue
        if in_ctor and "end of method" in l:
            in_ctor = False
            continue
        if not in_ctor:
            continue
        c = re.search(r"ldc\.(?:r4|r8) (-?[0-9.eE+-]+)\s*$", l) or re.search(r"ldc\.i4(?:\.s)? (-?\d+)\s*$", l)
        s = re.search(r"ldc\.i4\.(m1|[0-8])\s*$", l)
        if c:
            last = float(c.group(1))
        elif s:
            last = -1.0 if s.group(1) == "m1" else float(s.group(1))
        st = re.search(r"stfld \S+(?: \S+)? [\w.]*?MyObjectBuilder_(\w+)::(\w+)\s*$", l)
        if st and last is not None:
            defaults[st.group(1)][st.group(2)] = last
            last = None


# Von Hand geprüfte Einträge (Stufe 2): {"Typ": [Eintrag …]} mit Feldern wie oben plus scale/component/invert
if EXTRA:
    try:
        extra = json.load(open(EXTRA, encoding="utf-8"))
    except FileNotFoundError:
        extra = {}
    done = set()
    for key, lst in extra.items():
        if key.startswith("_"):
            continue
        # geprüfte Einträge vorn (im Spiel stehen z. B. die Sensor-Reichweiten vor den Schaltern)
        rest = [y for y in auto.get(key, []) if not any(y["field"] == e["field"] and y.get("component") == e.get("component") for e in lst)]
        auto[key] = list(lst) + rest
        done |= {m.group(0) for e in lst for m in re.finditer(r'\w+\.CreateTerminalControls "[^"]+"', e["source"])}
    # bewusst ausgelassen (Begründung in der Zusatzdatei und docs/analyse/terminal-quellen.md)
    done |= {x["source"] for x in extra.get("_skip", [])}
    review = [r for r in review if r["source"] not in done]

# Standardwerte aus dem ObjectBuilder-Konstruktor (auch für Zusatzeinträge ohne eigenen Standard, ohne Umrechnung)
for key, lst in auto.items():
    for e in lst:
        if e.get("default") is not None or e.get("scale") or e.get("component") or e.get("range") or e["type"] in ("color", "string"):
            continue
        chain_keys = [key]
        while parents.get(chain_keys[-1]) and parents[chain_keys[-1]] not in chain_keys:
            chain_keys.append(parents[chain_keys[-1]])
        d = next((defaults[k][e["field"]] for k in chain_keys if e["field"] in defaults.get(k, {})), None)
        if d is not None:
            e["default"] = d
        elif e["type"] == "bool":
            e["default"] = 0.0


def is_block(t):
    seen = set()
    while t and t not in seen:
        if t == "CubeBlock":
            return True
        seen.add(t)
        t = parents.get(t)
    return False


blocks = {t for t in set(parents) | set(order) if is_block(t)} | {"CubeBlock"}
out = {
    "_note": "Terminal-Einstellungen je ObjectBuilder-Typ, abgeleitet aus Sandbox.Game/SpaceEngineers.Game (CreateTerminalControls, GetObjectBuilderCubeBlock) und SpaceEngineers.ObjectBuilders/VRage.Game (Standardwerte, Vererbung, Feldreihenfolge). Fundstelle je Eintrag in „source“. Erzeugt mit tools/terminal-tabelle.sh.",
    "parents": {k: v for k, v in parents.items() if k in blocks},
    "order": {k: v for k, v in order.items() if k in blocks and v},
    "types": {k: v for k, v in sorted(auto.items()) if k in blocks and v},
}
json.dump(out, open(OUT, "w", encoding="utf-8"), ensure_ascii=False, separators=(",", ":"))
json.dump(review, open(OUT.replace(".json", "-pruefen.json"), "w", encoding="utf-8"), ensure_ascii=False, indent=1)
n = sum(len(v) for v in out["types"].values())
print(f"{len(classes)} Klassen · {n} Einstellungen in {len(out['types'])} Typen · {len(review)} zum Prüfen")
