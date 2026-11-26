#!/usr/bin/env python3
"""Controleert of elke t("...")-tekst in src/ een Engelse vertaling heeft in src/i18n-en.ts.
Gebruik: python scripts/check-i18n.py   (geeft exitcode 1 als er iets ontbreekt)"""
import glob, json, re, sys
from pathlib import Path

root = Path(__file__).resolve().parent.parent
keys = set()
call = re.compile(r'\bt\(\s*"((?:[^"\\]|\\.)*)"')
for f in glob.glob(str(root / "src/**/*.ts*"), recursive=True):
    if f.endswith("i18n-en.ts"):
        continue
    for m in call.finditer(Path(f).read_text(encoding="utf-8")):
        keys.add(m.group(1).replace('\\"', '"'))

# Teksten die als variabele door t() gaan: taalnamen, modellen, onderdelen.
keys |= set(re.findall(r'label:\s*"([^"]+)"', (root / "src/api.ts").read_text(encoding="utf-8")))
def walk(o):
    if isinstance(o, dict):
        for k, v in o.items():
            if k in ("label", "description") and isinstance(v, str):
                keys.add(v)
            else:
                walk(v)
    elif isinstance(o, list):
        for x in o:
            walk(x)
walk(json.loads((root / "core/manifest.json").read_text(encoding="utf-8")))
keys |= set(re.findall(r'\["([^"]+)", "[^"]+", "[^"]+"\]', (root / "src/screens/Licenses.tsx").read_text(encoding="utf-8")))

# Namen en beschrijvingen van de ingebouwde sjablonen (komen uit Rust).
for name, desc in re.findall(r'base\("builtin-[^"]+", "([^"]+)", "([^"]+)"', (root / "core/src/templates.rs").read_text(encoding="utf-8")):
    keys.update([name, desc])

# Vaste foutmeldingen uit Rust (komen via errText() door t()).
for f in list(glob.glob(str(root / "core/src/*.rs"))) + list(glob.glob(str(root / "src-tauri/src/*.rs"))):
    src = Path(f).read_text(encoding="utf-8")
    src = src.split("#[cfg(test)]")[0]
    keys |= {k.replace('\\"', '"') for k in re.findall(r'Error::Msg\(\s*"((?:[^"\\]|\\.)*)"', src)}
    keys |= set(re.findall(r'#\[error\("([^"{}]*)"\)\]', src))
    # Meldingen per HTTP-status in een match-arm: `401 if notion => "…".into(),`
    keys |= {k.replace('\\"', '"') for k in re.findall(r'\b\d{3}(?: \| \d{3})*(?: if \w+)? => "((?:[^"\\]|\\.)*)"\.into\(\)', src)}

fail = False
for code in ("en", "fr", "de", "ar"):
    path = root / f"src/i18n-{code}.ts"
    if not path.exists():
        print(f"Ontbreekt: {path.name}")
        fail = True
        continue
    src = path.read_text(encoding="utf-8")
    tr = dict((json.loads(f'"{k}"'), json.loads(f'"{v}"')) for k, v in re.findall(r'^\s*"((?:[^"\\]|\\.)*)":\s*"((?:[^"\\]|\\.)*)",?$', src, re.M))
    missing = sorted(k for k in keys if k not in tr)
    unused = sorted(k for k in tr if k not in keys)
    bad_vars = [k for k, v in tr.items() if set(re.findall(r"\{\w+\}", k)) != set(re.findall(r"\{\w+\}", v))]
    for title, rows in ((f"Ontbreekt in {code.upper()}", missing), (f"Niet meer gebruikt in {code.upper()}", unused), (f"Variabelen kloppen niet in {code.upper()}", bad_vars)):
        if rows:
            print(f"{title} ({len(rows)}):")
            for r in rows:
                print("  ", r)
    print(f"{code.upper()}: {len(keys)} teksten, {len(tr)} vertalingen.")
    fail = fail or bool(missing or bad_vars)
sys.exit(1 if fail else 0)
