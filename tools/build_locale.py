#!/usr/bin/env python3
"""Generate independent, language-locked AtomicBeacon web interfaces for CI builds.

Run in a disposable checkout BEFORE compiling the Rust firmware. The embedded
index.html / setup.html are rewritten in place only when --apply is provided.
The independent USB-Control.html file is emitted for the selected locale.

Source is the existing bilingual HTML and translation tables. Protocol names,
numeric identifiers and diagnostic logs are intentionally not translated.
"""
from __future__ import annotations

import argparse
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LANGUAGE_INIT = '''const key="atomicbeacon.language";
let language;
try{language=localStorage.getItem(key)}catch(e){}
if(language!=="en" && language!=="zh-TW")language=/^zh\\b/i.test(navigator.language||"")?"zh-TW":"en";'''
LANGUAGE_SET = '''function setLang(next){
 language=next;
 try{localStorage.setItem(key,next)}catch(e){}
 document.documentElement.lang=next;
 const select=document.getElementById("hybrid-language");
 if(select)select.value=next;
 translate(document.body);
}'''
LANGUAGE_API = 'window.HybridLanguage={get:()=>language,set:setLang};'


def transform(source: str, locale: str) -> str:
    if source.count(LANGUAGE_INIT) != 1:
        raise ValueError("Expected one language selection bootstrap (source layout changed)")
    source = source.replace(LANGUAGE_INIT, 'const language=' + repr(locale).replace("'", '"') + ';')
    if source.count(LANGUAGE_SET) != 1:
        raise ValueError("Expected one setLang function (source layout changed)")
    source = source.replace(
        LANGUAGE_SET,
        'function setLang(){\n document.documentElement.lang=language;\n translate(document.body);\n}'
    )
    start = source.find('function init(){\n const holder=document.createElement("label");')
    end_marker = ' setLang(language);'
    end = source.find(end_marker, start)
    if start == -1 or end == -1:
        raise ValueError("Expected one language selector initialization")
    # Remove the language selector entirely; each image has its own fixed locale.
    source = source[:start] + 'function init(){\n' + source[end:]
    if source.count(LANGUAGE_API) != 1:
        raise ValueError("Expected language public API (source layout changed)")
    source = source.replace(LANGUAGE_API, 'window.HybridLanguage={get:()=>language};')
    if source.count('const language=') != 1:
        raise ValueError("Locale selection was not locked")
    source = source.replace('<html lang="en">', '<html lang="' + ('zh-Hant' if locale == 'zh-TW' else 'en') + '">', 1)
    source = source.replace('<html lang="zh-Hant">', '<html lang="' + ('zh-Hant' if locale == 'zh-TW' else 'en') + '">', 1)
    return source


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument('--locale', choices=['zh-TW', 'en'], required=True)
    parser.add_argument('--apply', action='store_true', help='Modify data HTML in disposable checkout')
    parser.add_argument('--out', type=Path, help='Directory for locale-specific USB HTML')
    args = parser.parse_args()
    target = args.out or ROOT / 'output'
    target.mkdir(parents=True, exist_ok=True)

    # Always generate the USB controller from the canonical bilingual source.
    usb = transform((ROOT / 'USB-Control.html').read_text(encoding='utf-8'), args.locale)
    (target / ('USB-Control-' + args.locale + '.html')).write_text(usb, encoding='utf-8')
    if args.apply:
        for rel in ('data/index.html', 'data/setup.html'):
            path = ROOT / rel
            path.write_text(transform(path.read_text(encoding='utf-8'), args.locale), encoding='utf-8')
    print('Generated independent locale:', args.locale)


if __name__ == '__main__':
    main()
