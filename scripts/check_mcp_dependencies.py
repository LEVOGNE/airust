import pathlib
import subprocess

root = pathlib.Path(__file__).resolve().parents[1]
for feature in [None, "mcp"]:
    args = ["cargo", "tree", "--locked", "--no-default-features", "--edges", "normal", "--prefix", "none", "--format", "{p}"]
    if feature:
        args.extend(["--features", feature])
    lines = subprocess.check_output(args, cwd=root, text=True).splitlines()
    names = {line.split()[0] for line in lines if line.strip()}
    forbidden = {"airust-pdf-backend", "axum", "reqwest", "rusqlite", "fastembed", "ort", "jsonschema", "dhat"}
    if feature is None:
        forbidden.update(["rmcp", "tokio", "tokio-util"])
    assert not names & forbidden, (feature, names & forbidden)
    if feature:
        assert "rmcp" in names and "tokio" in names
features = subprocess.check_output(
    ["cargo", "tree", "--locked", "--no-default-features", "--edges", "normal,features",
     "--invert", "serde_json", "--prefix", "none"], cwd=root, text=True)
assert 'serde_json feature "float_roundtrip"' in features, \
    "serde_json must parse floats exactly in normal builds; dev-dependencies hide this from cargo test"
print("Default and MCP dependency boundaries verified; serde_json parses floats exactly.")
