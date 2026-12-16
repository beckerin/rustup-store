#!/usr/bin/env python3
"""Query docs.rs rustdoc JSON for a crate: search items and show signatures.

docs.rs serves each crate's rustdoc JSON (zstd-compressed) at
https://docs.rs/crate/<crate>/<version>/json. These files are large
(gpui-component is ~25 MB), so this script downloads one once, caches it,
and prints only what is asked for.

Usage:
  rdj.py fetch  <crate> [--version V]
  rdj.py search <crate> <query> [--kind K] [--methods] [--limit N] [--version V]
  rdj.py show   <crate> <path>  [--all-traits] [--version V]

<crate> is the crates.io name (gpui-component, gpui-base, gpui, gpui-kit ...).
--version defaults to the version in the nearest Cargo.lock, else "latest".
Cache: $RDJ_CACHE or ~/.cache/rustdoc-json.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import shutil
import subprocess
import sys
import urllib.request
from pathlib import Path

CACHE = Path(os.environ.get("RDJ_CACHE", Path.home() / ".cache" / "rustdoc-json"))

# Traits implemented by almost everything; hidden from `show` unless --all-traits.
NOISY_TRAITS = {
    "Any", "Borrow", "BorrowMut", "From", "Into", "TryFrom", "TryInto", "ToOwned",
    "Send", "Sync", "Unpin", "Freeze", "UnwindSafe", "RefUnwindSafe", "Same",
    "CloneToUninit", "VZip", "Instrument", "WithSubscriber", "Pointable",
    "Equivalent", "Comparable", "ToString", "PolicyExt", "ErasedDestructor",
    "MaybeSendSync", "DowncastSync", "Downcast", "AsAny", "NoneValue",
    "IntoEither", "ToSmolStr", "ToCompactString", "ArchivePointee", "LayoutRaw",
}


# ---------------------------------------------------------------- loading

def lock_version(crate: str) -> str | None:
    """Version of `crate` pinned in the nearest Cargo.lock, if any."""
    d = Path.cwd()
    for p in [d, *d.parents]:
        lock = p / "Cargo.lock"
        if lock.is_file():
            text = lock.read_text()
            m = re.search(
                r'\[\[package\]\]\s*name = "' + re.escape(crate) + r'"\s*version = "([^"]+)"',
                text,
            )
            return m.group(1) if m else None
    return None


def decompress(data: bytes) -> bytes:
    try:
        from compression import zstd  # Python 3.14+

        return zstd.decompress(data)
    except ImportError:
        pass
    if shutil.which("zstd"):
        return subprocess.run(
            ["zstd", "-dq", "-c"], input=data, capture_output=True, check=True
        ).stdout
    sys.exit("error: need Python 3.14+ or the `zstd` command to decompress rustdoc JSON")


def fetch(crate: str, version: str | None) -> Path:
    version = version or lock_version(crate) or "latest"
    out = CACHE / f"{crate}-{version}.json"
    if out.is_file() and version != "latest":
        return out
    url = f"https://docs.rs/crate/{crate}/{version}/json"
    print(f"downloading {url}", file=sys.stderr)
    req = urllib.request.Request(url, headers={"User-Agent": "rdj-skill-script"})
    try:
        with urllib.request.urlopen(req, timeout=120) as r:
            raw = r.read()
    except Exception as e:  # noqa: BLE001
        sys.exit(f"error: could not download {url}: {e}")
    data = decompress(raw)
    CACHE.mkdir(parents=True, exist_ok=True)
    if version == "latest":
        real = json.loads(data).get("crate_version") or "latest"
        out = CACHE / f"{crate}-{real}.json"
    out.write_bytes(data)
    return out


class Doc:
    def __init__(self, path: Path):
        self.j = json.loads(path.read_text())
        self.index = self.j["index"]
        self.paths = self.j["paths"]
        self.crate = self.paths[str(self.j["root"])]["path"][0]
        # impl item id -> impl id, to find the owner of a method
        self.owner: dict[str, str] = {}
        for iid, it in self.index.items():
            imp = it["inner"].get("impl")
            if imp:
                for m in imp["items"]:
                    self.owner[str(m)] = iid

    def path_of(self, id_) -> str:
        p = self.paths.get(str(id_))
        return "::".join(p["path"]) if p else ""

    def kind(self, it) -> str:
        return next(iter(it["inner"]))


# ---------------------------------------------------------------- rendering

def gargs(a) -> str:
    if not a:
        return ""
    if "angle_bracketed" in a:
        ab = a["angle_bracketed"]
        parts = []
        for x in ab["args"]:
            if "type" in x:
                parts.append(ty(x["type"]))
            elif "lifetime" in x:
                parts.append(x["lifetime"])
            elif "const" in x:
                parts.append(x["const"].get("expr", "_"))
            else:
                parts.append("_")
        for c in ab.get("constraints", []):
            b = c.get("binding", {})
            if "equality" in b:
                eq = b["equality"]
                parts.append(f"{c['name']} = {ty(eq['type']) if 'type' in eq else eq}")
            elif "constraint" in b:
                parts.append(f"{c['name']}: {bounds(b['constraint'])}")
        return f"<{', '.join(parts)}>" if parts else ""
    if "parenthesized" in a:
        p = a["parenthesized"]
        out = f"({', '.join(ty(t) for t in p['inputs'])})"
        if p.get("output"):
            out += f" -> {ty(p['output'])}"
        return out
    return ""


def bound(b) -> str:
    if "trait_bound" in b:
        tb = b["trait_bound"]
        mod = {"maybe": "?", "maybe_const": "~const "}.get(tb.get("modifier"), "")
        return f"{mod}{tb['trait']['path']}{gargs(tb['trait'].get('args'))}"
    if "outlives" in b:
        return b["outlives"]
    if "use" in b:
        return f"use<{', '.join(map(str, b['use']))}>"
    return "?"


def bounds(bs) -> str:
    return " + ".join(bound(b) for b in bs)


def ty(t) -> str:
    if t is None:
        return "()"
    k, v = next(iter(t.items()))
    if k == "resolved_path":
        return f"{v['path']}{gargs(v.get('args'))}"
    if k in ("generic", "primitive"):
        return v
    if k == "borrowed_ref":
        lt = f"{v['lifetime']} " if v.get("lifetime") else ""
        return f"&{lt}{'mut ' if v['is_mutable'] else ''}{ty(v['type'])}"
    if k == "raw_pointer":
        return f"*{'mut' if v['is_mutable'] else 'const'} {ty(v['type'])}"
    if k == "tuple":
        return f"({', '.join(ty(x) for x in v)}{',' if len(v) == 1 else ''})"
    if k == "slice":
        return f"[{ty(v)}]"
    if k == "array":
        return f"[{ty(v['type'])}; {v['len']}]"
    if k == "impl_trait":
        return f"impl {bounds(v)}"
    if k == "dyn_trait":
        ts = [f"{x['trait']['path']}{gargs(x['trait'].get('args'))}" for x in v["traits"]]
        if v.get("lifetime"):
            ts.append(v["lifetime"])
        return f"dyn {' + '.join(ts)}"
    if k == "qualified_path":
        tr = v.get("trait")
        st = ty(v["self_type"])
        base = f"<{st} as {tr['path']}>" if tr and tr.get("path") else st
        return f"{base}::{v['name']}{gargs(v.get('args'))}"
    if k == "function_pointer":
        s = v["sig"]
        out = f"fn({', '.join(ty(x[1]) for x in s['inputs'])})"
        return out + (f" -> {ty(s['output'])}" if s.get("output") else "")
    if k == "infer":
        return "_"
    if k == "pat":
        return ty(v["type"])
    return f"<{k}>"


def generics(g, skip_synthetic=True) -> tuple[str, str]:
    params = []
    for p in g.get("params", []):
        kind = p["kind"]
        if "type" in kind:
            if skip_synthetic and kind["type"].get("is_synthetic"):
                continue
            b = kind["type"].get("bounds") or []
            params.append(p["name"] + (f": {bounds(b)}" if b else ""))
        elif "lifetime" in kind:
            params.append(p["name"])
        elif "const" in kind:
            params.append(f"const {p['name']}: {ty(kind['const']['type'])}")
    preds = []
    for w in g.get("where_predicates", []):
        if "bound_predicate" in w:
            bp = w["bound_predicate"]
            preds.append(f"{ty(bp['type'])}: {bounds(bp['bounds'])}")
        elif "lifetime_predicate" in w:
            lp = w["lifetime_predicate"]
            preds.append(f"{lp['lifetime']}: {' + '.join(lp['outlives'])}")
    return (f"<{', '.join(params)}>" if params else "", f" where {', '.join(preds)}" if preds else "")


def fn_sig(name: str, f) -> str:
    s = f["sig"]
    ins = []
    for pname, pt in s["inputs"]:
        if pname == "self":
            if pt == {"generic": "Self"}:
                ins.append("self")
            elif "borrowed_ref" in pt and pt["borrowed_ref"]["type"] == {"generic": "Self"}:
                ins.append("&mut self" if pt["borrowed_ref"]["is_mutable"] else "&self")
            else:
                ins.append(f"self: {ty(pt)}")
        else:
            ins.append(f"{pname}: {ty(pt)}")
    gp, wh = generics(f["generics"])
    h = f.get("header", {})
    pre = "".join(
        w for c, w in (("is_const", "const "), ("is_async", "async "), ("is_unsafe", "unsafe ")) if h.get(c)
    )
    out = f" -> {ty(s['output'])}" if s.get("output") else ""
    return f"{pre}fn {name}{gp}({', '.join(ins)}){out}{wh}"


def first_line(docs: str | None) -> str:
    if not docs:
        return ""
    for line in docs.strip().splitlines():
        if line.strip():
            return line.strip()
    return ""


# ---------------------------------------------------------------- commands

def cmd_search(doc: Doc, query: str, kind: str | None, methods: bool, limit: int) -> None:
    q = query.lower()
    hits = []
    if methods:
        for iid, it in doc.index.items():
            if "function" not in it["inner"] or not it.get("name") or q not in it["name"].lower():
                continue
            imp_id = doc.owner.get(iid)
            owner = ""
            if imp_id:
                imp = doc.index[imp_id]["inner"]["impl"]
                if imp.get("blanket_impl") or imp.get("is_synthetic"):
                    continue
                owner = ty(imp["for"])
                if imp.get("trait"):
                    owner = f"<{owner} as {imp['trait']['path']}>"
            elif doc.path_of(iid):
                owner = "::".join(doc.path_of(iid).split("::")[:-1])
            else:
                # trait method declaration: find the trait that lists it
                for tid, t in doc.index.items():
                    tr = t["inner"].get("trait")
                    if tr and int(iid) in tr["items"]:
                        owner = f"trait {doc.path_of(tid) or t['name']}"
                        break
            hits.append((owner, fn_sig(it["name"], it["inner"]["function"]), first_line(it.get("docs"))))
        hits.sort()
        for owner, sig, d in hits[:limit]:
            print(f"{owner}  {sig}" + (f"\n    // {d}" if d else ""))
    else:
        for pid, p in doc.paths.items():
            if p["crate_id"] != 0:
                continue
            full = "::".join(p["path"])
            if q in full.lower() and (not kind or p["kind"] == kind):
                d = first_line(doc.index.get(pid, {}).get("docs"))
                hits.append((p["kind"], full, d))
        hits.sort(key=lambda h: (len(h[1]), h[1]))
        for k, full, d in hits[:limit]:
            print(f"{k:10} {full}" + (f"  // {d}" if d else ""))
    if len(hits) > limit:
        print(f"... {len(hits) - limit} more (use --limit)")
    if not hits:
        print("no matches")


def resolve(doc: Doc, path: str) -> list[str]:
    path = path.replace("-", "_")
    want = path.split("::")
    if want[0] != doc.crate:
        want_tail = want
    else:
        want_tail = want[1:]
    exact, tail = [], []
    for pid, p in doc.paths.items():
        if p["crate_id"] != 0 or pid not in doc.index:
            continue
        pp = p["path"]
        if pp == want or pp[1:] == want_tail:
            exact.append(pid)
        elif pp[-len(want_tail):] == want_tail:
            tail.append(pid)
    return exact or tail


def show_impl_items(doc: Doc, imp) -> None:
    for mid in imp["items"]:
        m = doc.index.get(str(mid))
        if not m:
            continue
        k = doc.kind(m)
        if k == "function":
            print(f"    {fn_sig(m['name'], m['inner']['function'])}")
        elif k == "assoc_type":
            t = m["inner"]["assoc_type"].get("type")
            print(f"    type {m['name']}" + (f" = {ty(t)}" if t else ""))
        elif k == "assoc_const":
            print(f"    const {m['name']}: {ty(m['inner']['assoc_const']['type'])}")
        else:
            continue
        d = first_line(m.get("docs"))
        if d:
            print(f"        // {d}")


def cmd_show(doc: Doc, path: str, all_traits: bool) -> None:
    ids = resolve(doc, path)
    if not ids:
        sys.exit(f"no item matching `{path}` in {doc.crate}; try `search`")
    if len(ids) > 1:
        print(f"`{path}` matches several items; showing the first. Others:")
        for i in ids[1:]:
            print(f"  {doc.paths[i]['kind']:10} {doc.path_of(i)}")
        print()
    it = doc.index[ids[0]]
    k = doc.kind(it)
    inner = it["inner"][k]
    print(f"{k} {doc.path_of(ids[0])}\n")
    if it.get("docs"):
        print(it["docs"].strip() + "\n")

    if k == "function":
        print(fn_sig(it["name"], inner))
        return
    if k == "type_alias":
        gp, _ = generics(inner["generics"])
        print(f"type {it['name']}{gp} = {ty(inner['type'])}")
        return
    if k == "module":
        for cid in inner["items"]:
            c = doc.index.get(str(cid))
            if c and c.get("name"):
                print(f"  {doc.kind(c):10} {c['name']}  {first_line(c.get('docs'))}")
        return
    if k == "trait":
        gp, wh = generics(inner["generics"])
        sup = f": {bounds(inner['bounds'])}" if inner.get("bounds") else ""
        print(f"trait {it['name']}{gp}{sup}{wh}")
        show_impl_items(doc, inner)
        impls = [doc.index[str(i)]["inner"]["impl"] for i in inner.get("implementations", []) if str(i) in doc.index]
        if impls:
            print("\nimplemented for: " + ", ".join(sorted({ty(i["for"]) for i in impls})))
        return

    # struct / enum / union
    gp, wh = generics(inner.get("generics", {}))
    print(f"{k} {it['name']}{gp}{wh}")
    if k == "struct":
        sk = inner["kind"]
        fields = sk.get("plain", {}).get("fields", []) if isinstance(sk, dict) else []
        for fid in fields:
            f = doc.index.get(str(fid))
            if f:
                print(f"    pub {f['name']}: {ty(f['inner']['struct_field'])}")
        if isinstance(sk, dict) and sk.get("plain", {}).get("has_stripped_fields"):
            print("    // private fields")
    if k == "enum":
        for vid in inner["variants"]:
            v = doc.index.get(str(vid))
            if v:
                d = first_line(v.get("docs"))
                print(f"    {v['name']}" + (f"  // {d}" if d else ""))

    inherent, traits = [], []
    for iid in inner.get("impls", []):
        imp_it = doc.index.get(str(iid))
        if not imp_it:
            continue
        imp = imp_it["inner"]["impl"]
        if imp.get("blanket_impl") or imp.get("is_synthetic"):
            continue
        (traits if imp.get("trait") else inherent).append(imp)

    if inherent:
        print("\nmethods:")
        for imp in inherent:
            show_impl_items(doc, imp)
    shown = [i for i in traits if all_traits or i["trait"]["path"].split("::")[-1] not in NOISY_TRAITS]
    if shown:
        print("\ntrait impls (import the trait to call its methods):")
        for imp in shown:
            neg = "!" if imp.get("is_negative") else ""
            print(f"  impl {neg}{imp['trait']['path']}{gargs(imp['trait'].get('args'))}")
            provided = imp.get("provided_trait_methods") or []
            if imp["items"] and not all(
                doc.kind(doc.index[str(m)]) != "function" for m in imp["items"] if str(m) in doc.index
            ):
                show_impl_items(doc, imp)
            if provided:
                names = sorted(provided)
                more = f", ... (+{len(names) - 25}, see `show` on the trait)" if len(names) > 25 else ""
                print(f"    provided: {', '.join(names[:25])}{more}")


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    for name in ("fetch", "search", "show"):
        p = sub.add_parser(name)
        p.add_argument("crate")
        if name == "search":
            p.add_argument("query")
            p.add_argument("--kind", help="struct, enum, trait, function, module, macro, ...")
            p.add_argument("--methods", action="store_true", help="search method/function names inside impls")
            p.add_argument("--limit", type=int, default=40)
        if name == "show":
            p.add_argument("path", help="e.g. button::Button, Button, StyledExt")
            p.add_argument("--all-traits", action="store_true")
        p.add_argument("--version")
    a = ap.parse_args()

    path = fetch(a.crate, a.version)
    if a.cmd == "fetch":
        print(path)
        return
    doc = Doc(path)
    if a.cmd == "search":
        cmd_search(doc, a.query, a.kind, a.methods, a.limit)
    else:
        cmd_show(doc, a.path, a.all_traits)


if __name__ == "__main__":
    main()
