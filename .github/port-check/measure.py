"""What a resource costs a host's crate to compile, and The Forge's library as a whole, in each tree that the arguments
name: `measure.py forge before=base after=.`. Lives on the lane's branch alone."""

import json
import os
import pathlib
import re
import subprocess
import sys
import time

HEAD = pathlib.Path(__file__).resolve().parents[2]
RUST = SHOP = CRATE = OUT = HEAD

MANIFEST = """[package]
name = "halogen-cost"
version = "0.0.0"
edition.workspace = true
publish = false

[lib]
test = false
doctest = false

[dependencies]
app = { package = "halogen-shop", path = "../shop" }
halogen = { path = "../../halogen" }
laravel-rust.workspace = true
"""

FULL_ARGUMENTS = """record_title_attribute = Product::name,
    soft_deletes = Product::deleted_at,
    globally_searchable_attributes = [Product::name, Product::sku]
"""

FULL_HOOKS = """impl halogen::ResourceHooks for ProductResource {
    fn export(export: halogen::export::ExportAction<Product>) -> halogen::export::ExportAction<Product> {
        export
    }

    fn import(import: halogen::import::ImportAction<Product>) -> halogen::import::ImportAction<Product> {
        import.columns([halogen::import::ImportColumn::new(Product::name)])
    }
"""


def minimal():
    return (SHOP / "tags.rs").read_text().replace("crate::", "app::")


def full():
    source = (SHOP / "products.rs").read_text().replace("crate::", "app::")
    for old, new in [
        ("record_title_attribute = Product::name\n", FULL_ARGUMENTS),
        ("impl halogen::ResourceHooks for ProductResource {\n", FULL_HOOKS),
    ]:
        assert source.count(old) == 1, old
        source = source.replace(old, new)
    return source


def write_crate(source, copies):
    (CRATE / "src").mkdir(parents=True, exist_ok=True)
    (CRATE / "Cargo.toml").write_text(MANIFEST)
    for old in (CRATE / "src").glob("*.rs"):
        old.unlink()
    modules = [f"resource_{index}" for index in range(copies)]
    for module in modules:
        (CRATE / "src" / f"{module}.rs").write_text(source)
    lib = "#![allow(dead_code)]\n\npub use app::models;\n" + "".join(f"pub mod {module};\n" for module in modules)
    (CRATE / "src/lib.rs").write_text(lib)
    manifest = RUST / "Cargo.toml"
    text = manifest.read_text()
    if '"examples/cost"' not in text:
        manifest.write_text(text.replace('    "examples/demo",\n', '    "examples/demo",\n    "examples/cost",\n', 1))


def run(*command, stdout=None, env=None):
    print("+", " ".join(command), flush=True)
    started = time.monotonic()
    process = subprocess.Popen(command, cwd=RUST, stdout=stdout, env={**os.environ, **(env or {})})
    _, status, usage = os.wait4(process.pid, 0)
    process.returncode = os.waitstatus_to_exitcode(status)
    if process.returncode:
        sys.exit(f"{command} failed")
    return time.monotonic() - started, usage.ru_utime + usage.ru_stime, usage.ru_maxrss / 1024


def fastest(source, *command, runs=3):
    samples = []
    for _ in range(runs):
        source.touch()
        samples.append(run(*command))
    return [round(min(sample[part] for sample in samples), 2) for part in range(3)]


def llvm_lines(package, name, *flags):
    path = OUT / name
    with path.open("w") as file:
        run("cargo", "llvm-lines", "-p", package, "--lib", "--profile", "ci", *flags, stdout=file)
    total = re.search(r"^\s*(\d+)\s+(\d+)\s+\(TOTAL\)", path.read_text(), re.M)
    return [int(total[1]), int(total[2])]


def expanded(name):
    wrapper = OUT / "expand.sh"
    wrapper.write_text(
        '#!/bin/sh\nrustc=$1\nshift\ncase " $* " in\n*" --crate-name halogen_cost "*)\n'
        '    RUSTC_BOOTSTRAP=1 exec "$rustc" "$@" -Zunpretty=expanded ;;\nesac\nexec "$rustc" "$@"\n'
    )
    wrapper.chmod(0o755)
    (CRATE / "src/lib.rs").touch()
    path = OUT / name
    with path.open("w") as file:
        run("cargo", "rustc", "-p", "halogen-cost", "--lib", "--profile", "ci", stdout=file, env={"RUSTC_WRAPPER": str(wrapper)})
    text = path.read_text()
    return [text.count("\n"), len(text)]


def cost(kind, source, few, many):
    measured = {}
    for copies in (few, many):
        write_crate(source, copies)
        lib = CRATE / "src/lib.rs"
        target = ["-p", "halogen-cost", "--lib", "--profile", "ci"]
        run("cargo", "check", *target)
        run("cargo", "build", *target)
        measured[copies] = {
            "check": fastest(lib, "cargo", "check", *target),
            "build": fastest(lib, "cargo", "build", *target),
            "llvm_lines": llvm_lines("halogen-cost", f"{kind}-{copies}.llvm-lines.txt"),
        }
        measured[copies]["expanded"] = expanded(f"{kind}-{copies}.rs")
    added = many - few
    each = {
        part: [round((late - early) / added, 2) for early, late in zip(measured[few][part], measured[many][part])]
        for part in measured[few]
    }
    return {"copies": measured, "each": each}


def forge():
    target = ["-p", "halogen-demo", "--lib", "--profile", "ci"]
    run("cargo", "build", *target, "--timings")
    lib = RUST / "examples/demo/src/lib.rs"
    run("cargo", "check", *target)
    return {
        "check": fastest(lib, "cargo", "check", *target),
        "build": fastest(lib, "cargo", "build", *target),
        "llvm_lines": llvm_lines("halogen-demo", "forge.llvm-lines.txt"),
    }


def halogen():
    driver = ["--features", "laravel-rust/database-postgres"]
    target = ["-p", "halogen", "--lib", "--profile", "ci", *driver]
    run("cargo", "build", *target)
    return {
        "build": fastest(RUST / "halogen/src/lib.rs", "cargo", "build", *target),
        "llvm_lines": llvm_lines("halogen", "halogen.llvm-lines.txt", *driver),
    }


PARTS = {
    "minimal": lambda: cost("minimal", minimal(), 1, 11),
    "full": lambda: cost("full", full(), 1, 6),
    "halogen": halogen,
    "forge": forge,
}


def choose(name, root):
    global RUST, SHOP, CRATE, OUT
    RUST = pathlib.Path(root).resolve() / "rust"
    SHOP = RUST / "examples/shop/src/admin/resources"
    CRATE = RUST / "examples/cost"
    OUT = HEAD / "measure" / name
    OUT.mkdir(parents=True, exist_ok=True)


def main():
    part, *trees = sys.argv[1:]
    report = {}
    for tree in trees:
        name, root = tree.split("=")
        choose(name, root)
        report[name] = PARTS[part]()
    path = HEAD / "measure" / f"{part}.json"
    path.write_text(json.dumps(report, indent=2))
    print(path.read_text())


main()
