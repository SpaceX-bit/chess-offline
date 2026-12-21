#!/usr/bin/env python3
"""Генератор собственных фигур Chess Offline (SVG, 100x100).

Все формы нарисованы с нуля для этого проекта и распространяются под GPL-3.0.
Запуск: python3 tools/make_pieces.py
"""
import os

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "assets", "pieces")

THEMES = {
    "w": {"fill": "#f6f0e4", "stroke": "#2a2622", "accent": "#c9b99a"},
    "b": {"fill": "#3b3a44", "stroke": "#121116", "accent": "#7b7a8a"},
}

# Общая подставка под всеми фигурами.
BASE = '<rect x="22" y="80" width="56" height="9" rx="4"/><rect x="28" y="74" width="44" height="8" rx="3"/>'

SHAPES = {
    "P": (
        '<circle cx="50" cy="29" r="11"/>'
        '<path d="M38 74 C38 60 44 54 45 46 L55 46 C56 54 62 60 62 74 Z"/>'
        '<rect x="37" y="43" width="26" height="6" rx="3"/>'
    ),
    "R": (
        '<path d="M29 22 H38 V29 H45 V22 H55 V29 H62 V22 H71 V40 H29 Z"/>'
        '<path d="M34 40 H66 L62 74 H38 Z"/>'
        '<rect x="31" y="38" width="38" height="5" rx="2"/>'
    ),
    "N": (
        '<path d="M30 74 C30 58 35 50 44 43 C39 40 34 42 29 47 L27 40 L40 27 L42 17 L49 23 '
        'C62 23 73 34 71 54 C70 63 68 69 70 74 Z"/>'
        '<path d="M44 43 C50 41 54 37 55 32" fill="none"/>'
    ),
    "B": (
        '<circle cx="50" cy="17" r="5"/>'
        '<path d="M50 23 C67 35 67 52 58 60 H42 C33 52 33 35 50 23 Z"/>'
        '<rect x="37" y="58" width="26" height="7" rx="3"/>'
        '<path d="M40 65 H60 L66 74 H34 Z"/>'
    ),
    "Q": (
        '<circle cx="31" cy="20" r="4"/><circle cx="50" cy="15" r="4"/><circle cx="69" cy="20" r="4"/>'
        '<path d="M27 42 L32 24 L41 37 L50 19 L59 37 L68 24 L73 42 Z"/>'
        '<path d="M29 42 H71 L64 66 H36 Z"/>'
        '<rect x="34" y="63" width="32" height="7" rx="3"/>'
    ),
    "K": (
        '<rect x="46" y="8" width="8" height="24" rx="2"/><rect x="39" y="14" width="22" height="8" rx="2"/>'
        '<path d="M50 32 C37 28 28 40 33 52 L37 66 H63 L67 52 C72 40 63 28 50 32 Z"/>'
        '<rect x="34" y="63" width="32" height="7" rx="3"/>'
    ),
}

# Мелкие детали поверх формы (линии и глаз), рисуются цветом акцента.
DETAILS = {
    "P": "",
    "R": '<path d="M38 52 H62 M39 62 H61" fill="none"/>',
    "N": '<circle cx="52" cy="33" r="2.6" stroke="none" class="eye"/>',
    "B": '<path d="M51 30 L57 38" fill="none"/>',
    "Q": '<path d="M42 52 H58" fill="none"/>',
    "K": '<path d="M42 50 H58" fill="none"/>',
}


def build(color: str, kind: str) -> str:
    t = THEMES[color]
    detail = DETAILS[kind].replace('class="eye"', f'fill="{t["accent"]}"')
    return (
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100" width="100" height="100">'
        f'<g fill="{t["fill"]}" stroke="{t["stroke"]}" stroke-width="2.6" stroke-linejoin="round" stroke-linecap="round">'
        f"{BASE}{SHAPES[kind]}"
        "</g>"
        f'<g stroke="{t["accent"]}" stroke-width="2" stroke-linecap="round">{detail}</g>'
        "</svg>\n"
    )


def main() -> None:
    os.makedirs(OUT, exist_ok=True)
    for color in THEMES:
        for kind in SHAPES:
            path = os.path.join(OUT, f"{color}{kind}.svg")
            with open(path, "w", encoding="utf-8") as f:
                f.write(build(color, kind))
    print("Готово: 12 фигур в", os.path.abspath(OUT))


if __name__ == "__main__":
    main()
