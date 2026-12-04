import json
import sys
from pathlib import Path


class Crate:
    def __init__(self, path):
        self.raw = json.loads(Path(path).read_text())
        self.index = self.raw["index"]
        self.paths = self.raw["paths"]
        self.root = str(self.raw["root"])

    def name_of(self, item_id):
        entry = self.paths.get(str(item_id))
        if entry:
            return "::".join(entry["path"])
        item = self.index.get(str(item_id))
        return item.get("name") if item else f"#{item_id}"

    def render(self, ty):
        if ty is None:
            return "()"
        if not isinstance(ty, dict):
            return str(ty)
        kind, value = next(iter(ty.items()))
        if kind == "resolved_path":
            args = self.render_args(value.get("args"))
            base = self.name_of(value["id"]) if value.get("id") is not None else value.get("path", "?")
            return base + args
        if kind == "generic":
            return value
        if kind == "primitive":
            return value
        if kind == "borrowed_ref":
            mutable = "mut " if value.get("is_mutable") else ""
            return f"&{mutable}{self.render(value['type'])}"
        if kind == "raw_pointer":
            return f"*{'mut' if value.get('is_mutable') else 'const'} {self.render(value['type'])}"
        if kind == "slice":
            return f"[{self.render(value)}]"
        if kind == "array":
            return f"[{self.render(value['type'])}; {value.get('len')}]"
        if kind == "tuple":
            return "(" + ", ".join(self.render(t) for t in value) + ")"
        if kind == "impl_trait":
            return "impl " + " + ".join(self.render_bound(b) for b in value)
        if kind == "dyn_trait":
            return "dyn " + " + ".join(self.name_of(t["trait"]["id"]) for t in value.get("traits", []))
        if kind == "qualified_path":
            return f"<{self.render(value.get('self_type'))}>::{value.get('name')}"
        if kind == "function_pointer":
            return "fn(...)"
        return kind

    def render_args(self, args):
        if not args or not isinstance(args, dict):
            return ""
        paren = args.get("parenthesized")
        if paren:
            inputs = ", ".join(self.render(t) for t in paren.get("inputs", []))
            return f"({inputs}) -> {self.render(paren.get('output'))}"
        inner = args.get("angle_bracketed")
        if not inner:
            return ""
        parts = []
        for arg in inner.get("args", []):
            if isinstance(arg, dict) and "type" in arg:
                parts.append(self.render(arg["type"]))
            elif isinstance(arg, dict) and "lifetime" in arg:
                parts.append(arg["lifetime"])
            elif isinstance(arg, dict) and "const" in arg:
                parts.append(json.dumps(arg["const"], sort_keys=True, default=str))
        for constraint in inner.get("constraints", []):
            binding = constraint.get("binding", {}) if isinstance(constraint, dict) else {}
            if "equality" in binding:
                term = binding["equality"]
                parts.append(f"{constraint.get('name')} = {self.render(term.get('type')) if isinstance(term, dict) else term}")
        return "<" + ", ".join(parts) + ">" if parts else ""

    def render_bound(self, bound):
        if isinstance(bound, dict) and "trait_bound" in bound:
            return self.name_of(bound["trait_bound"]["trait"]["id"]) + self.render_args(bound["trait_bound"]["trait"].get("args"))
        return str(bound)

    def signature(self, item):
        inner = item["inner"]
        if "function" in inner:
            sig = inner["function"]["sig"]
            params = ", ".join(f"{name}: {self.render(ty)}" for name, ty in sig["inputs"])
            generics = inner["function"].get("generics", {})
            bounds = []
            for param in generics.get("params", []):
                kind = param.get("kind", {})
                if "type" in kind:
                    bounds.append(param["name"] + ": " + " + ".join(self.render_bound(b) for b in kind["type"].get("bounds", [])))
            where = f" [{'; '.join(bounds)}]" if bounds else ""
            return f"fn({params}) -> {self.render(sig.get('output'))}{where}"
        if "struct_field" in inner:
            return self.render(inner["struct_field"])
        if "constant" in inner:
            return "const " + self.render(inner["constant"].get("type"))
        if "assoc_const" in inner:
            return "const " + self.render(inner["assoc_const"].get("type"))
        if "assoc_type" in inner:
            return "type"
        if "variant" in inner:
            kind = inner["variant"].get("kind")
            if isinstance(kind, dict) and "tuple" in kind:
                return "variant (" + ", ".join(self.field_type(f) for f in kind["tuple"]) + ")"
            if isinstance(kind, dict) and "struct" in kind:
                return "variant {" + ", ".join(f"{self.index[str(f)]['name']}: {self.field_type(f)}" for f in kind["struct"].get("fields", [])) + "}"
            return "variant " + str(kind)
        return next(iter(inner))

    def field_type(self, field_id):
        if field_id is None:
            return "_"
        field = self.index.get(str(field_id))
        return self.render(field["inner"]["struct_field"]) if field else "?"

    def public(self, item):
        return item.get("visibility") == "public"

    def surface(self):
        out = {}
        for item_id, entry in self.paths.items():
            if entry.get("crate_id") != 0:
                continue
            item = self.index.get(item_id)
            if not item or not self.public(item):
                continue
            path = "::".join(entry["path"])
            out[path] = entry["kind"] + " " + self.signature(item) if entry["kind"] in ("function", "constant") else entry["kind"]
            inner = item["inner"]
            body = inner.get("struct") or inner.get("enum") or inner.get("union") or inner.get("trait")
            if not body:
                continue
            kind_inner = body.get("kind", {})
            if isinstance(kind_inner, dict) and "plain" in kind_inner:
                for field in kind_inner["plain"].get("fields", []):
                    f = self.index.get(str(field))
                    if f and self.public(f):
                        out[f"{path}.{f['name']}"] = "field " + self.signature(f)
            for variant in body.get("variants", []):
                v = self.index.get(str(variant))
                if v:
                    out[f"{path}::{v['name']}"] = self.signature(v)
            for member in body.get("items", []):
                m = self.index.get(str(member))
                if m:
                    out[f"{path}::{m['name']}"] = "trait item " + self.signature(m)
            for impl_id in body.get("impls", []):
                impl = self.index.get(str(impl_id))
                if not impl:
                    continue
                data = impl["inner"]["impl"]
                if data.get("is_synthetic") or data.get("blanket_impl") is not None:
                    continue
                trait = data.get("trait")
                if trait is not None:
                    out[f"{path} impl {self.name_of(trait['id'])}{self.render_args(trait.get('args'))}"] = "impl"
                    continue
                for member in data.get("items", []):
                    m = self.index.get(str(member))
                    if m and self.public(m):
                        out[f"{path}::{m['name']}"] = self.signature(m)
        return out


class Comparison:
    def __init__(self, old, new):
        self.old = Crate(old).surface()
        self.new = Crate(new).surface()

    def report(self):
        added = sorted(set(self.new) - set(self.old))
        removed = sorted(set(self.old) - set(self.new))
        changed = sorted(k for k in set(self.old) & set(self.new) if self.old[k] != self.new[k])
        print(f"old items {len(self.old)}, new items {len(self.new)}")
        for title, keys, source in (("ADDED", added, self.new), ("REMOVED", removed, self.old), ("CHANGED", changed, None)):
            print(f"{title} {len(keys)}")
            for key in keys:
                if source is None:
                    print(f"  {key}\n    old: {self.old[key]}\n    new: {self.new[key]}")
                else:
                    print(f"  {key}: {source[key]}")
        return 0 if not removed and not changed else 1


if __name__ == "__main__":
    sys.exit(Comparison(sys.argv[1], sys.argv[2]).report())
