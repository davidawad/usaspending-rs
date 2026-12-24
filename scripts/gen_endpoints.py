#!/usr/bin/env python3
"""Generate the typed USAspending client from the vendored API Blueprint contracts.

Usage: python3 -I scripts/gen_endpoints.py [contracts_dir] [out_dir]
Defaults: contracts/ and src/generated/ relative to the repo root.

Reads every contracts/v{1,2}/**.md file, parses each action (method + path),
its path/query parameters, request attributes, response attributes and the
file's Data Structures, then writes:

  src/generated/spec.rs      ENDPOINTS: one static Endpoint per action
  src/generated/<group>.rs   per-endpoint modules (Request/Response types)
                             and a <Group> accessor with one async method
                             per endpoint
  src/generated/mod.rs       module list and Client accessors

Endpoints the live API routes without a contract are declared in EXTRAS.
Hand-tuned overrides live in NAME_OVERRIDES / FIELD_OVERRIDES.
"""

import json
import pathlib
import re
import sys
import textwrap

ROOT = pathlib.Path(__file__).resolve().parent.parent
ARGS = [a for a in sys.argv[1:] if not a.startswith("--")]
CONTRACTS = pathlib.Path(ARGS[0]) if len(ARGS) > 0 else ROOT / "contracts"
OUT = pathlib.Path(ARGS[1]) if len(ARGS) > 1 else ROOT / "src" / "generated"

METHODS = ("GET", "POST", "PUT", "PATCH", "DELETE")
FLAGS = {"required", "optional", "nullable", "fixed", "fixed-type", "sample", "default"}
SKIP_ITEMS = {
    "default", "members", "sample", "include", "properties", "items", "schema", "body",
    "headers", "example", "examples", "attributes", "parameters", "request", "response",
}
RUST_KEYWORDS = {
    "as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "fn", "for",
    "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return",
    "self", "Self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use",
    "where", "while", "async", "await", "dyn", "abstract", "become", "box", "do", "final",
    "macro", "override", "priv", "typeof", "unsized", "virtual", "yield", "try", "gen",
}
# Response numbers default to f64; these names are integers.
INT_NAMES = {
    "page", "limit", "next", "previous", "total", "fiscal_year", "fiscal_period", "fiscal_quarter",
    "fy", "year", "period", "depth", "count", "total_count", "last_record_unique_id",
}
# Request numbers default to i64; names containing these are amounts (f64).
FLOAT_HINTS = ("amount", "bound", "value", "obligation", "outlay", "lower", "upper", "dollar")

# Deprecated endpoints the contracts do not mark in their header (decorated
# `@deprecated` in the API source).
DEPRECATED_PATHS = {"/api/v1/references/filter/", "/api/v1/references/hash/"}

# Contract paths that disagree with the live route (urls*.py at the pinned commit).
# A list value splits one contract into several routes.
PATH_FIXES = {
    "v2/references/cfda/totals/cfda.md": ["/api/v2/references/cfda/totals/{cfda}/"],
    "v2/references/assistance_listing.md": [
        "/api/v2/references/assistance_listing/",
        "/api/v2/references/assistance_listing/{code}/",
    ],
}

# Contracts the live API does not route (404 at the pinned commit and live,
# 2026-12-12). Wrappers exist; status is Unavailable.
UNROUTED = {
    "v2/federal_accounts/federal_account_id/available_program_activity.md",
    "v2/agency/toptier_code/def_code.md",
}

# Routes registered without a trailing slash (`^spending_by_category$`); the
# slashed form 404s. Every other path gets a trailing slash.
NO_SLASH = {"/api/v2/search/spending_by_category/"}

# (group, path) -> method name, where the generic naming reads badly.
NAME_OVERRIDES = {
    ("agency", "/api/v2/agency/{toptier_code}/"): "overview",
    ("recipient", "/api/v2/recipient/"): "list",
    ("recipient", "/api/v2/recipient/{recipient_id}/"): "overview",
    ("recipient", "/api/v2/recipient/duns/"): "duns_list",
    ("recipient", "/api/v2/recipient/duns/{recipient_id}/"): "duns_overview",
    ("awards", "/api/v2/awards/{award_id}/"): "award",
    ("federal_accounts", "/api/v2/federal_accounts/"): "list",
    ("federal_accounts", "/api/v2/federal_accounts/{account_number}/"): "account",
    ("references", "/api/v2/references/agency/{id}/"): "agency",
    ("search", "/api/v2/search/spending_by_category/"): "spending_by_category",
    ("spending", "/api/v2/spending/"): "explorer",
    ("subawards", "/api/v2/subawards/"): "list",
    ("transactions", "/api/v2/transactions/"): "list",
    ("federal_obligations", "/api/v2/federal_obligations/"): "list",
}

# Live routes with no contract file (usaspending_api/**/urls*.py at the pinned commit).
EXTRAS = [
    dict(
        method="GET", path="/api/v2/bulk_download/list_database_download_files/",
        title="List Database Download Files",
        doc="Returns the latest full and subset PostgreSQL database dump files.",
        query=[], body=[], example_body=None,
    ),
    dict(
        method="POST", path="/api/v2/bulk_download/list_unlinked_awards_files/",
        title="List Unlinked Awards Files",
        doc="Returns the unlinked-awards download files for one toptier agency.",
        query=[], body=[("toptier_code", "String", "Toptier agency code (CGAC/FREC).")],
        example_body='{"toptier_code": "097"}',
    ),
]


# --------------------------------------------------------------------------- parsing

def split_top(s, sep=","):
    out, depth, cur = [], 0, ""
    for ch in s:
        if ch in "[(":
            depth += 1
        elif ch in "])":
            depth -= 1
        if ch == sep and depth == 0:
            out.append(cur.strip())
            cur = ""
        else:
            cur += ch
    if cur.strip():
        out.append(cur.strip())
    return out


class Item:
    def __init__(self, indent, text):
        self.indent, self.text, self.children, self.lines = indent, text, [], []

    def __repr__(self):
        return f"Item({self.text!r}, {len(self.children)})"


def list_tree(lines):
    """Parse an indented MSON list block into a tree of Items."""
    root = Item(-1, "")
    stack = [root]
    for raw in lines:
        line = raw.expandtabs(4)
        stripped = line.lstrip()
        indent = len(line) - len(stripped)
        if stripped.startswith(("+ ", "- ")) or stripped in ("+", "-"):
            node = Item(indent, stripped[2:].strip())
            while stack[-1].indent >= indent:
                stack.pop()
            stack[-1].children.append(node)
            stack.append(node)
        else:
            stack[-1].lines.append(raw.expandtabs(4))
    return root


def parse_attr(text):
    """`name`: example (flags, type) - desc  ->  dict or None."""
    text = text.strip()
    if text.startswith("`"):
        end = text.find("`", 1)
        if end < 0:
            return None
        name, rest = text[1:end], text[end + 1:]
    else:
        m = re.match(r"([A-Za-z_][\w\-]*(?: [\w\-]+)*?)\s*(?=[:(]|$)", text)
        if not m:
            return None
        name, rest = m.group(1), text[m.end():]
    if name.split(":")[0].strip().lower() in SKIP_ITEMS:
        return None
    groups = list(re.finditer(r"\((.*)\)", rest))
    if not groups:
        return None
    inner = groups[-1].group(1)
    # Pick the outermost parenthetical that carries type/flag tokens.
    m = re.search(r"\(([^()]*(?:\[[^\]]*\])?[^()]*)\)\s*(?:-.*)?$", rest)
    if m:
        inner = m.group(1)
    tokens = split_top(inner)
    flags = {t.lower() for t in tokens if t.lower() in FLAGS}
    types = [t for t in tokens if t.lower() not in FLAGS and not t.lower().startswith("default")]
    example = None
    em = re.match(r"\s*:\s*(.*?)\s*\(", rest)
    if em:
        example = em.group(1).strip()
    desc = ""
    dm = re.search(r"\)\s*-\s*(.*)$", rest)
    if dm:
        desc = dm.group(1).strip()
    return dict(
        name=name.strip(), type=(types[0] if types else "string"), flags=flags,
        example=example, desc=desc,
    )


def item_desc(item):
    d = " ".join(l.strip() for l in item.lines if l.strip())
    return d


def attrs_from(item):
    """Attribute dicts (with nested children) under an Attributes/Parameters item."""
    out = []
    for ch in item.children:
        a = parse_attr(ch.text)
        if a is None:
            continue
        if not a["desc"]:
            a["desc"] = item_desc(ch)
        a["children"] = attrs_from(ch) if a["type"].lower() in ("object", "array") else []
        a["members"] = [
            m.text.strip("` ") for c in ch.children if c.text.lower().startswith("members")
            for m in c.children
        ]
        out.append(a)
    return out


def body_text(item):
    lines = [l for l in item.lines]
    while lines and not lines[0].strip():
        lines.pop(0)
    while lines and not lines[-1].strip():
        lines.pop()
    if not lines:
        return None
    s = textwrap.dedent("\n".join(lines)).strip()
    return s or None


def find(item, prefix):
    return [c for c in item.children if c.text.lower().startswith(prefix)]


def type_of_header(text):
    m = re.match(r".*\(([^()]*)\)\s*$", text)
    if not m:
        return None
    toks = split_top(m.group(1))
    types = [t for t in toks if t.lower() not in FLAGS]
    return types[0] if types else "object"


HEADING = re.compile(r"^(#{1,6})\s+(.*?)\s*$")


def parse_contract(path):
    rel = path.relative_to(CONTRACTS).as_posix()
    text = path.read_text(encoding="utf-8")
    lines = text.splitlines()
    head = "\n".join(lines[:12]).lower()
    deprecated = "deprecat" in head
    unavailable = "not available" in head or "under development" in head

    actions, structs = [], {}
    # Contracts without a path in any heading are served at their file location.
    resource = dict(path="/api/" + rel[:-3] + "/", title=path.stem)
    cur = None  # current action dict, collects lines
    in_ds = False
    ds_cur = None  # (name, type, lines)

    def flush_ds():
        nonlocal ds_cur
        if ds_cur:
            name, typ, body = ds_cur
            structs[name] = dict(type=typ, tree=list_tree(body))
        ds_cur = None

    for line in lines:
        hm = HEADING.match(line)
        if hm:
            title = hm.group(2)
            if "data structure" in title.lower():
                in_ds, cur = True, None
                flush_ds()
                continue
            brackets = re.findall(r"\[([^\[\]]*)\]", title)
            last = brackets[-1].strip() if brackets else None
            if last and (last.startswith("/") or last.split(" ")[0] in METHODS):
                in_ds = False
                flush_ds()
                clean = re.sub(r"\s*\[[^\[\]]*\]", "", title).strip()
                parts = last.split(None, 1)
                if parts[0] in METHODS:
                    method = parts[0]
                    p = parts[1].strip() if len(parts) > 1 else resource["path"]
                    cur = dict(method=method, path=p, title=clean or resource["title"], lines=[])
                    actions.append(cur)
                else:
                    resource = dict(path=last, title=clean)
                    cur = None
                continue
            if title.strip() in METHODS and not in_ds:
                cur = dict(method=title.strip(), path=resource["path"], title=resource["title"],
                           lines=[])
                actions.append(cur)
                continue
            if in_ds:
                t = type_of_header(title)
                if t is not None:
                    flush_ds()
                    nm = re.sub(r"\s*\(.*$", "", title).strip()
                    ds_cur = (nm, t, [])
                # sub-heading inside a struct (e.g. "#### Contracts") keeps collecting
                continue
            if cur is not None:
                cur["lines"].append(line)
            continue
        if in_ds:
            if ds_cur:
                ds_cur[2].append(line)
        elif cur is not None:
            cur["lines"].append(line)
    flush_ds()

    out = []
    for a in actions:
        tree = list_tree(a.pop("lines"))
        reqs = find(tree, "request")
        resps = [r for r in find(tree, "response") if re.match(r"response\s+2\d\d", r.text.lower())]
        params, req_attrs, req_attr_type, example_body = [], [], None, None
        for blk in [tree] + reqs:
            for p in find(blk, "parameters"):
                params += attrs_from(p)
        for r in reqs[:1] or []:
            pass
        for r in reqs:
            for at in find(r, "attributes"):
                if not req_attrs:
                    req_attr_type = type_of_header(at.text)
                    req_attrs = attrs_from(at)
            for b in find(r, "body"):
                if example_body is None:
                    example_body = body_text(b)
        for at in find(tree, "attributes"):  # attributes directly under the action
            if not req_attrs:
                req_attr_type = type_of_header(at.text)
                req_attrs = attrs_from(at)
        resp_attrs, resp_type = [], None
        for r in resps[:1]:
            for at in find(r, "attributes"):
                resp_type = type_of_header(at.text) or "object"
                resp_attrs = attrs_from(at)
        a.update(
            contract=rel, deprecated=deprecated or a["path"] in DEPRECATED_PATHS,
            unavailable=unavailable or rel in UNROUTED, params=params, req_attrs=req_attrs,
            req_attr_type=req_attr_type, example_body=example_body,
            resp_attrs=resp_attrs, resp_type=resp_type, structs=structs,
            doc=first_paragraph(lines),
        )
        if rel in PATH_FIXES:
            orig = set(re.findall(r"\{([^}?]+)\}", a["path"]))
            for fixed in PATH_FIXES[rel]:
                b = dict(a, path=fixed)
                keep = set(re.findall(r"\{([^}?]+)\}", fixed))
                b["params"] = [p for p in a["params"] if p["name"] in keep or p["name"] not in orig]
                b["uri_query_drop"] = orig - keep
                out.append(b)
        else:
            out.append(a)
    return out


def first_paragraph(lines):
    seen = False
    para = []
    for l in lines:
        if HEADING.match(l):
            if seen:
                break
            seen = True
            continue
        if seen:
            if l.strip():
                para.append(l.strip())
            elif para:
                break
    return " ".join(para)


# --------------------------------------------------------------------------- naming

def snake(name):
    s = re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", name)
    s = re.sub(r"[^A-Za-z0-9]+", "_", s).strip("_").lower()
    if not s:
        s = "field"
    if s[0].isdigit():
        s = "f_" + s
    if s in RUST_KEYWORDS:
        s = s + "_"
    return s


def camel(name):
    parts = re.split(r"[^A-Za-z0-9]+", name)
    s = "".join(p[:1].upper() + p[1:] for p in parts if p)
    if not s:
        s = "Anon"
    if s[0].isdigit():
        s = "T" + s
    return s


def split_path(path):
    """'/api/v2/a/{b}/c/{?x,y}' -> ('/api/v2/a/{b}/c/', [b], [x, y])."""
    query = []
    for q in re.findall(r"\{\?([^}]*)\}", path):
        query += [x.strip() for x in q.split(",") if x.strip()]
    base = re.sub(r"\{\?[^}]*\}", "", path)
    pparams = re.findall(r"\{([^}?]+)\}", base)
    return base, pparams, query


def group_and_name(base):
    segs = [s for s in base.split("/") if s]
    assert segs[0] == "api", base
    version = segs[1]
    rest = segs[2:]
    if version == "v1":
        group = "v1"
    else:
        group, rest = rest[0], rest[1:]
    name_segs = [s for s in rest if not s.startswith("{")]
    return group, "_".join(snake(s) for s in name_segs)


# --------------------------------------------------------------------------- type mapping

PRIM = {"float": "f64", "string": "String", "boolean": "bool", "bool": "bool", "date": "String",
        "integer": "i64", "int": "i64", "file": "String"}


class Module:
    """Rust items for one endpoint module."""

    def __init__(self, structs, request_side):
        self.ds = structs
        self.items = {}  # name -> rust source
        self.order = []
        self.req = request_side
        self.resolving = set()

    def number(self, field):
        f = (field or "").lower()
        if self.req:
            return "f64" if any(h in f for h in FLOAT_HINTS) else "i64"
        return "i64" if f in INT_NAMES else "f64"

    def map(self, t, field, children=(), owner=None):
        t = t.strip()
        tl = t.lower()
        if tl in PRIM:
            return PRIM[tl]
        if tl == "number":
            return self.number(field)
        if tl.startswith("enum["):
            inner = [x.strip().lower() for x in split_top(t[5:-1])]
            if all(x == "string" for x in inner):
                return "String"
            if all(x == "number" for x in inner):
                return self.number(field)
            if all(x in ("integer", "int") for x in inner):
                return "i64"
            return "Value"
        if tl.startswith("array[") or tl.startswith("fixed-type array["):
            inner = t[t.index("[") + 1:-1]
            parts = split_top(inner)
            if len(parts) != 1:
                return "Vec<Value>"
            it = parts[0]
            if it.lower() == "number":
                return "Vec<f64>" if not self.req else "Vec<" + self.number(field) + ">"
            return f"Vec<{self.map(it, field)}>"
        if tl == "array":
            return "Vec<Value>"
        if tl == "object":
            if children and owner:
                nm = self.unique(owner + camel(field))
                self.emit_struct(nm, children)
                return nm
            return "Value"
        if t in self.ds:
            return self.named(t)
        return "Value"

    def unique(self, nm):
        base, i = nm, 2
        while nm in self.items or nm in self.resolving or nm in ("Request", "Response") and False:
            nm = f"{base}{i}"
            i += 1
        return nm

    def named(self, t):
        rust = camel(t)
        if rust in ("Request", "Response", "Value", "Vec", "String", "Option", "Map"):
            rust = rust + "Type"
        if rust in self.items or rust in self.resolving:
            return rust
        d = self.ds[t]
        typ = d["type"].strip()
        tree = d["tree"]
        tl = typ.lower()
        fields = self.collect_fields(t)
        if tl in ("object",) or (tl not in PRIM and tl != "number" and not tl.startswith(("enum", "array"))
                                 and tl in {k.lower() for k in self.ds}):
            if not fields:
                return "Value"
            self.resolving.add(rust)
            self.emit_struct(rust, fields)
            self.resolving.discard(rust)
            return rust
        if tl == "array":
            vals = [c.text for c in tree.children if parse_attr(c.text) is None]
            return "Vec<String>" if vals and all(v.startswith("`") for v in vals) else "Vec<Value>"
        return self.map(typ, t)

    def collect_fields(self, t, seen=None):
        seen = seen or set()
        if t in seen or t not in self.ds:
            return []
        seen.add(t)
        d = self.ds[t]
        base = d["type"].strip()
        fields = []
        if base in self.ds:
            fields += self.collect_fields(base, seen)
        fields += attrs_from(d["tree"])
        # later definitions win
        by = {}
        for f in fields:
            by[f["name"]] = f
        return list(by.values())

    def emit_struct(self, name, fields, extra_doc=None):
        self.items[name] = None  # reserve
        rows, used = [], set()
        for f in fields:
            fname = snake(f["name"])
            while fname in used or fname == "extra":
                fname += "_"
            used.add(fname)
            override = FIELD_OVERRIDES.get(f"{CURRENT['contract']}:{f['name']}") or FIELD_OVERRIDES.get(f["name"])
            if override:
                rt = self.map(override, f["name"], (), name)
            else:
                rt = self.map(f["type"], f["name"], f.get("children", ()), name)
            if rt == name:
                rt = f"Box<{rt}>"
            rows.append((f, fname, rt))
        src = []
        if extra_doc:
            src.append(doc_lines(extra_doc, ""))
        src.append("#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]")
        src.append(f"pub struct {name} {{")
        for f, fname, rt in rows:
            d = f.get("desc") or ""
            req = "required" in f["flags"]
            note = ("Required. " if req else "") + d
            if note.strip():
                src.append(doc_lines(note, "    "))
            attrs = []
            if fname != f["name"]:
                attrs.append(f'rename = "{esc(f["name"])}"')
            attrs.append("default")
            if self.req:
                attrs.append('skip_serializing_if = "Option::is_none"')
            else:
                lenient = {"String": "string", "f64": "f64", "i64": "i64", "bool": "bool"}.get(rt)
                if lenient:
                    attrs.append(f'deserialize_with = "crate::lenient::{lenient}"')
                attrs.append('skip_serializing_if = "Option::is_none"')
            src.append(f"    #[serde({', '.join(attrs)})]")
            src.append(f"    pub {fname}: Option<{rt}>,")
        src.append("    /// Fields the contract does not declare, kept verbatim.")
        src.append("    #[serde(flatten)]")
        src.append("    pub extra: Map<String, Value>,")
        src.append("}")
        self.items[name] = "\n".join(src)
        self.order.append(name)


# MSON type overrides where the live API disagrees with the contract (found by
# the fixture test against responses recorded 2026-12-12). Keys are a field
# name (everywhere) or "<contract>:<field>" (that contract only). "Value" means
# untyped JSON; "float" forces f64.
FIELD_OVERRIDES = {
    # echoes whatever the sort column holds (number, date or text)
    "last_record_sort_value": "Value",
    "award_generated_internal_id": "string",
    "v2/reporting/agencies/overview.md:tas_account_discrepancies_totals": "Value",
    "v2/reporting/agencies/toptier_code/overview.md:tas_account_discrepancies_totals": "Value",
    "v2/agency/awards/count.md:results": "Value",
    "v2/federal_accounts/federal_account_id/available_object_classes.md:results": "Value",
    "v2/agency/toptier_code/budgetary_resources.md:agency_data_by_year": "array[AgencyData]",
    "v2/spending.md:total": "float",
}

# Response-type overrides (MSON) keyed by endpoint path.
RESPONSE_OVERRIDES = {
    # the contract documents {results: [...]}; the API returns the bare array
    "/api/v2/references/assistance_listing/": "array[AssistanceListingObject]",
}
CURRENT = {"contract": None}


def esc(s):
    return s.replace("\\", "\\\\").replace('"', '\\"')


def doc_lines(text, indent):
    text = re.sub(r"\s+", " ", text).strip()
    text = text.replace("[", "\\[").replace("]", "\\]").replace("<", "\\<").replace(">", "\\>")
    text = re.sub(r"(https?://\S+)", r"<\1>", text.replace("\\<", "<").replace("\\>", ">")) \
        if False else text
    wrapped = textwrap.wrap(text, 92) or [""]
    return "\n".join(f"{indent}/// {w}" for w in wrapped)


def raw_str(s):
    hashes = "#"
    while f'"{hashes}' in s:
        hashes += "#"
    return f'r{hashes}"{s}"{hashes}'


# --------------------------------------------------------------------------- generation

def build():
    endpoints = []
    for f in sorted(CONTRACTS.glob("v*/**/*.md")):
        for a in parse_contract(f):
            endpoints.append(a)
    for x in EXTRAS:
        endpoints.append(dict(
            method=x["method"], path=x["path"], title=x["title"], doc=x["doc"], contract=None,
            deprecated=False, unavailable=False, params=[],
            req_attrs=[dict(name=n, type="string", flags=set(), desc=d, children=[], members=[])
                       for n, _, d in x["body"]],
            req_attr_type="object", example_body=x["example_body"], resp_attrs=[],
            resp_type=None, structs={},
        ))

    # names
    for e in endpoints:
        base, pp, qp = split_path(e["path"])
        if not base.endswith("/"):
            base += "/"
        if base in NO_SLASH:
            base = base.rstrip("/")
        qp = [q for q in qp if q not in e.get("uri_query_drop", ())]
        e["base"], e["path_params"], e["uri_query"] = base, pp, qp
        e["group"], e["name"] = group_and_name(base)
    seen = {}
    for e in endpoints:
        seen.setdefault((e["group"], e["name"], e["method"]), []).append(e)
    for e in endpoints:
        key = (e["group"], e["base"])
        if key in NAME_OVERRIDES:
            e["name"] = NAME_OVERRIDES[key]
            continue
        clash = [x for x in endpoints if x is not e and x["group"] == e["group"] and x["name"] == e["name"]]
        if not e["name"]:
            e["name"] = e["group"] if not e["path_params"] else "by_" + "_".join(snake(p) for p in e["path_params"])
        elif clash and e["path_params"]:
            e["name"] += "_by_" + "_".join(snake(p) for p in e["path_params"])
    # method suffix when GET and POST share a name
    names = {}
    for e in endpoints:
        names.setdefault((e["group"], e["name"]), []).append(e)
    for (g, n), es in names.items():
        if len(es) > 1:
            for e in es:
                e["name"] = f"{n}_{e['method'].lower()}"
    names = {}
    for e in endpoints:
        k = (e["group"], e["name"])
        assert k not in names, f"duplicate endpoint name {k}: {e['path']} vs {names[k]['path']}"
        names[k] = e
    return endpoints


def gen_endpoint(e):
    """Return (module_src, method_src)."""
    ds = e["structs"]
    CURRENT["contract"] = e["contract"]
    is_get = e["method"] == "GET"
    pp = e["path_params"]
    # query/request fields
    params_by = {p["name"]: p for p in e["params"]}
    if is_get:
        qnames = [q for q in e["uri_query"]]
        qnames += [p["name"] for p in e["params"] if p["name"] not in pp and p["name"] not in qnames]
        qfields = [params_by.get(q, dict(name=q, type="string", flags=set(), desc="", children=[]))
                   for q in qnames]
        names_seen = {f["name"] for f in qfields}
        qfields += [a for a in e["req_attrs"] if a["name"] not in names_seen and a["name"] not in pp]
        req_fields = qfields
    else:
        req_fields = list(e["req_attrs"])
        extra_q = [q for q in e["uri_query"] if q not in pp]
        if extra_q:
            print(f"warn: POST with query params {e['path']}: {extra_q}", file=sys.stderr)
    e["query_fields"] = [f["name"] for f in req_fields] if is_get else []
    e["body_fields"] = [] if is_get else [f["name"] for f in req_fields]

    reqm = Module(ds, True)
    has_req = bool(req_fields) or not is_get
    if has_req:
        if not is_get and e["req_attr_type"] and e["req_attr_type"] in ds and not req_fields:
            req_fields = reqm.collect_fields(e["req_attr_type"])
        reqm.emit_struct("Request", req_fields,
                         extra_doc=("Query parameters." if is_get else "JSON request body."))
    respm = Module(ds, False)
    resp_alias = None
    rt = (e["resp_type"] or "").strip()
    if e["base"] in RESPONSE_OVERRIDES:
        resp_alias = respm.map(RESPONSE_OVERRIDES[e["base"]], "response")
    elif e["resp_attrs"]:
        respm.emit_struct("Response", e["resp_attrs"], extra_doc="Response body.")
    elif rt and rt.lower() not in ("object",):
        mapped = respm.map(rt, "response")
        resp_alias = mapped
    else:
        resp_alias = "Value"

    mod = []
    mod.append(f"/// Types for `{e['method']} {e['base']}`.")
    mod.append(f"pub mod {e['name']} {{")
    mod.append("    #[allow(unused_imports)]")
    mod.append("    use serde::{Deserialize, Serialize};")
    mod.append("    #[allow(unused_imports)]")
    mod.append("    use serde_json::{Map, Value};")
    mod.append("")
    for m in (reqm, respm):
        for nm in m.order:
            if m is respm and nm in reqm.items:
                continue
            mod.append(textwrap.indent(m.items[nm], "    "))
            mod.append("")
    # response-side structs that collide with request-side names
    clash = [nm for nm in respm.order if nm in reqm.items and nm != "Request"]
    if clash:
        raise SystemExit(f"type clash in {e['path']}: {clash}")
    if resp_alias:
        mod.append(f"    /// Response body.")
        mod.append(f"    pub type Response = {resp_alias};")
    mod.append("}")

    # method
    args = []
    for p in pp:
        args.append(f"{snake(p)}: impl std::fmt::Display")
    if has_req:
        args.append(f"req: &{e['name']}::Request")
    fmt_path = re.sub(r"\{[^}]+\}", "{}", e["base"])
    fmt_args = "".join(f", encode_segment(&{snake(p)}.to_string())" for p in pp)
    method = []
    title = e["title"] or e["name"]
    method.append(doc_lines(f"{title}.", "    "))
    method.append("    ///")
    method.append(f"    /// `{e['method']} {e['base']}`" + (f" (contract `{e['contract']}`)" if e["contract"] else " (no contract; live route)"))
    if e["doc"]:
        method.append("    ///")
        method.append(doc_lines(e["doc"], "    "))
    if e["deprecated"]:
        method.append('    #[deprecated(note = "deprecated by USAspending; see the endpoint contract")]')
    fn = e["name"]
    method.append(f"    pub async fn {fn}(&self{''.join(', ' + a for a in args)}) -> Result<{e['name']}::Response> {{")
    if pp:
        method.append(f'        let path = format!("{fmt_path}"{fmt_args});')
    else:
        method.append(f'        let path = "{e["base"]}";')
    pref = "&path" if pp else "path"
    if is_get:
        q = "Some(req)" if has_req else "None::<&()>"
        method.append(f"        self.client.get_typed({pref}, {q}).await")
    else:
        method.append(f"        self.client.send_typed(Method::{e['method'].title()}, {pref}, req).await")
    method.append("    }")
    return "\n".join(mod), "\n".join(method)


def example_query(e):
    out = []
    for p in e["params"]:
        if p["name"] in e["path_params"]:
            continue
    return out


# Path examples the contracts leave blank or get wrong (checked live 2026-12-12).
EXAMPLE_FIXES = {
    "cfda": "10.001",
    "federal_account": "020-1450",
    "bureau_slug": "bureau-of-the-census",
    "federal_account_id": "2715",
}


def example_path(e):
    out = []
    by = {p["name"]: p for p in e["params"]}
    for p in e["path_params"]:
        ex = by.get(p, {}).get("example")
        if ex:
            ex = ex.strip("`\"' ")
            if ex.startswith(p + "="):
                ex = ex[len(p) + 1:]
        ex = EXAMPLE_FIXES.get(p, ex)
        out.append((p, ex or ""))
    return out


def write(endpoints):
    OUT.mkdir(parents=True, exist_ok=True)
    groups = {}
    for e in endpoints:
        groups.setdefault(e["group"], []).append(e)
    mods = {}
    for g, es in sorted(groups.items()):
        es.sort(key=lambda e: (e["name"]))
        tname = camel(g) + "Api"
        mod_srcs, meth_srcs = [], []
        for e in es:
            m, f = gen_endpoint(e)
            mod_srcs.append(m)
            meth_srcs.append(f)
        src = [
            f"//! `{g}` endpoints. Generated by `scripts/gen_endpoints.py`; do not edit.",
            "#![allow(clippy::all, clippy::pedantic, missing_docs, rustdoc::all)]",
            "",
            "#[allow(unused_imports)]",
            "use crate::client::{encode_segment, Client, Method};",
            "use crate::Result;",
            "",
            f"/// Accessor for the `{g}` endpoint group: `client.{g}()`.",
            "#[derive(Clone, Copy)]",
            f"pub struct {tname}<'a> {{",
            "    pub(crate) client: &'a Client,",
            "}",
            "",
            f"impl<'a> {tname}<'a> {{",
            "\n\n".join(meth_srcs),
            "}",
            "",
            "\n\n".join(mod_srcs),
            "",
        ]
        (OUT / f"{g}.rs").write_text("\n".join(src))
        mods[g] = tname

    # spec.rs
    rows = []
    for e in sorted(endpoints, key=lambda e: (e["group"], e["name"])):
        status = "Unavailable" if e["unavailable"] else ("Deprecated" if e["deprecated"] else "Live")
        contract = f'Some("{e["contract"]}")' if e["contract"] else "None"
        exb = raw_str(e["example_body"]) if e["example_body"] and e["method"] != "GET" else None
        exb = f"Some({exb})" if exb else "None"
        exp = ", ".join(f'("{p}", "{esc(v)}")' for p, v in example_path(e))
        qf = ", ".join(f'"{esc(q)}"' for q in e["query_fields"])
        bf = ", ".join(f'"{esc(q)}"' for q in e["body_fields"])
        ppn = ", ".join(f'"{p}"' for p in e["path_params"])
        rows.append(textwrap.dedent(f"""\
            Endpoint {{
                group: "{e['group']}",
                name: "{e['name']}",
                method: Method::{e['method'].title()},
                path: "{e['base']}",
                title: "{esc(e['title'] or '')}",
                path_params: &[{ppn}],
                query_params: &[{qf}],
                body_params: &[{bf}],
                contract: {contract},
                status: Status::{status},
                example_path: &[{exp}],
                example_body: {exb},
            }},"""))
    spec = [
        "//! Every USAspending endpoint. Generated by `scripts/gen_endpoints.py`; do not edit.",
        "#![allow(clippy::all)]",
        "use crate::client::Method;",
        "use crate::endpoint::{Endpoint, Status};",
        "",
        f"/// All {len(endpoints)} endpoints, sorted by group then name.",
        "pub static ENDPOINTS: &[Endpoint] = &[",
        textwrap.indent("\n".join(rows), "    "),
        "];",
        "",
    ]
    (OUT / "spec.rs").write_text("\n".join(spec))

    modsrc = [
        "//! Generated endpoint groups. Regenerate with `just gen`.",
        "",
    ]
    for g in sorted(mods):
        modsrc.append(f"pub mod {g};")
    modsrc.append("pub mod spec;")
    modsrc.append("")
    modsrc.append("/// Decode `body` as the typed response of endpoint `group name`.")
    modsrc.append("/// Returns `None` for an unknown endpoint. Used by the fixture tests;")
    modsrc.append("/// also handy to check whether a live response still matches the contract.")
    modsrc.append("pub fn check_response(group: &str, name: &str, body: &str) -> Option<serde_json::Result<()>> {")
    modsrc.append("    let r = match (group, name) {")
    for e in sorted(endpoints, key=lambda e: (e["group"], e["name"])):
        modsrc.append(f'        ("{e["group"]}", "{e["name"]}") => serde_json::from_str::<{e["group"]}::{e["name"]}::Response>(body).map(drop),')
    modsrc.append("        _ => return None,")
    modsrc.append("    };")
    modsrc.append("    Some(r)")
    modsrc.append("}")
    modsrc.append("")
    modsrc.append("use crate::client::Client;")
    modsrc.append("")
    modsrc.append("impl Client {")
    for g, t in sorted(mods.items()):
        modsrc.append(f"    /// `{g}` endpoints.")
        modsrc.append(f"    pub fn {g}(&self) -> {g}::{t}<'_> {{")
        modsrc.append(f"        {g}::{t} {{ client: self }}")
        modsrc.append("    }")
    modsrc.append("}")
    modsrc.append("")
    modsrc.append("/// Names of the generated groups, in order.")
    modsrc.append("pub const GROUPS: &[&str] = &[" + ", ".join(f'"{g}"' for g in sorted(mods)) + "];")
    modsrc.append("")
    (OUT / "mod.rs").write_text("\n".join(modsrc))
    print(f"{len(endpoints)} endpoints in {len(mods)} groups -> {OUT}", file=sys.stderr)


if __name__ == "__main__":
    eps = build()
    if "--json" in sys.argv:
        print(json.dumps([dict(method=e["method"], group=e["group"], name=e["name"], path=e["base"],
                               path_params=e["path_params"], example_path=example_path(e),
                               example_body=e["example_body"], contract=e["contract"],
                               deprecated=e["deprecated"], unavailable=e["unavailable"]) for e in eps], indent=1))
        sys.exit(0)
    if "--list" in sys.argv:
        for e in eps:
            print(e["method"], e["group"], e["name"], e["base"], e["contract"],
                  "DEPRECATED" if e["deprecated"] else "", "UNAVAILABLE" if e["unavailable"] else "")
        sys.exit(0)
    write(eps)
