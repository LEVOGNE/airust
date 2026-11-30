import argparse
import json
import pathlib
import re
import subprocess


def main():
    parser = argparse.ArgumentParser(description="Verify the Cargo package contains only intended repository files.")
    parser.add_argument("--report", type=pathlib.Path)
    args = parser.parse_args()
    root = pathlib.Path(__file__).resolve().parents[1]
    command = ["cargo", "package", "--list", "--allow-dirty", "--locked", "--offline"]
    result = subprocess.run(command, cwd=root, text=True, capture_output=True, check=True)
    files = result.stdout.splitlines()
    allowed_files = {
        ".cargo_vcs_info.json", "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", "build.rs",
        "README.md", "STARTUP.md", "CHANGELOG.md", "CONTRIBUTING.md", "AGENTS.md", "ROADMAP.md",
        "LICENSE", "test.sh", "Dockerfile", ".dockerignore", "knowledge/train.json",
        "data/pdf/sample.pdf",
    }
    allowed_roots = {"src", "examples", "scripts", "tests", "docs"}
    required = {"Cargo.toml", "Cargo.lock", "README.md", "LICENSE", "src/lib.rs", "scripts/check_package.py"}
    evidence_inputs = {"docs/measurements/profile-practical-0.6.0/token-padding-pairs.csv"}
    max_bytes = 24 * 1024 * 1024
    unexpected = []
    for name in files:
        path = pathlib.PurePosixPath(name)
        if path.is_absolute() or ".." in path.parts or not path.parts:
            unexpected.append(name)
        elif name not in allowed_files and path.parts[0] not in allowed_roots:
            unexpected.append(name)
        elif path.parts[0] == "docs" and re.match(r"measurements$|validation-\d", path.parts[1]) \
                and path.suffix != ".md" and name not in evidence_inputs:
            unexpected.append(name)
    if unexpected or not (required | evidence_inputs).issubset(files):
        raise SystemExit(f"Unexpected package content: {unexpected}; "
                         f"missing required files: {sorted((required | evidence_inputs) - set(files))}")
    size = sum((root / name).stat().st_size for name in files if (root / name).is_file())
    if size > max_bytes:
        raise SystemExit(f"Package content is {size} bytes, above the budget of {max_bytes}; "
                         "keep measurement and validation data out of the crate.")
    if args.report:
        args.report.write_text(json.dumps({"files": files, "count": len(files), "bytes": size, "unexpected": unexpected,
                                          "scope": "Read-only dirty-tree listing; actual release packaging requires a clean commit."}, indent=2) + "\n")
    print(f"Package boundary verified: {len(files)} intended files, {size} bytes before compression.")


if __name__ == "__main__":
    main()
