"""kmd.json doc 필드 HTML → Rust doc (Markdown) 변환.

rustdoc은 Markdown을 지원:
- **bold**, *italic*, `code`
- [Link Text](url)
- # Heading
- - list item
- > blockquote
- ```code block```
"""
from __future__ import annotations

import copy
import html
import re
from html.parser import HTMLParser
from typing import Any


class _RustListConverter(HTMLParser):
    """HTML <ul>/<li> → Markdown 리스트 변환."""

    def __init__(self) -> None:
        super().__init__(convert_charrefs=False)
        self._depth: int = -1
        self._in_li: bool = False
        self._li_buffer: list[str] = []
        self._result: list[str] = []
        self._non_list_buffer: list[str] = []

    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        tag = tag.lower()
        if tag in ("ul", "ol"):
            if self._in_li and self._li_buffer:
                self._flush_li()
                self._in_li = False
            self._flush_non_list()
            self._depth += 1
            if self._depth > 0 and self._result:
                self._result.append("")
        elif tag == "li":
            self._flush_li()
            self._in_li = True
            self._li_buffer = []
        elif self._in_li:
            pass
        else:
            attr_str = "".join(f' {k}="{v}"' if v else f" {k}" for k, v in attrs)
            self._non_list_buffer.append(f"<{tag}{attr_str}>")

    def handle_endtag(self, tag: str) -> None:
        tag = tag.lower()
        if tag in ("ul", "ol"):
            self._flush_li()
            self._depth -= 1
            if self._depth >= 0 and self._result:
                self._result.append("")
        elif tag == "li":
            self._flush_li()
            self._in_li = False
        elif not self._in_li:
            self._non_list_buffer.append(f"</{tag}>")

    def handle_data(self, data: str) -> None:
        if self._in_li:
            self._li_buffer.append(data)
        else:
            self._non_list_buffer.append(data)

    def handle_entityref(self, name: str) -> None:
        self.handle_data(f"&{name};")

    def handle_charref(self, name: str) -> None:
        self.handle_data(f"&#{name};")

    def _flush_li(self) -> None:
        if not self._li_buffer:
            return
        content = "".join(self._li_buffer)
        content = re.sub(r"\s+", " ", content).strip()
        if not content:
            self._li_buffer = []
            return
        indent = "  " * max(self._depth, 0)
        self._result.append(f"{indent}- {content}")
        self._li_buffer = []

    def _flush_non_list(self) -> None:
        if self._non_list_buffer:
            combined = "".join(self._non_list_buffer)
            if combined.strip():
                self._result.append(combined)
            self._non_list_buffer = []

    def get_result(self) -> str:
        self._flush_li()
        self._flush_non_list()
        return "\n".join(self._result)


def _convert_lists_md(text: str) -> str:
    if "<ul" not in text.lower() and "<ol" not in text.lower():
        return text
    parser = _RustListConverter()
    parser.feed(text)
    return parser.get_result()


def doc_to_rustdoc(doc: str) -> str:
    """kmd doc 필드 → Rust doc (Markdown) 변환."""
    if not doc or not doc.strip():
        return ""

    text = doc

    # --- 1. <a href> → [text](url) ---
    def _replace_anchor(m: re.Match[str]) -> str:
        url = m.group(1) or m.group(2)
        label = re.sub(r"\s+", " ", m.group(3).strip())
        if not label:
            label = url
        return f"[{label}]({url})"

    text = re.sub(
        r"""<a\s+[^>]*?href\s*=\s*(?:'([^']*)'|"([^"]*)")[^>]*>(.*?)</a>""",
        _replace_anchor,
        text,
        flags=re.DOTALL | re.IGNORECASE,
    )

    # --- 2. 인라인 태그 → Markdown ---
    def _code_repl(m: re.Match[str]) -> str:
        inner = re.sub(r"\s+", " ", m.group(1).strip())
        return f"`{inner}`"

    def _bold_repl(m: re.Match[str]) -> str:
        inner = re.sub(r"\s+", " ", m.group(1).strip())
        return f"**{inner}**" if inner else ""

    def _italic_repl(m: re.Match[str]) -> str:
        inner = re.sub(r"\s+", " ", m.group(1).strip())
        return f"*{inner}*" if inner else ""

    text = re.sub(r"<code>(.*?)</code>", _code_repl, text, flags=re.DOTALL)
    text = re.sub(r"<b>(.*?)</b>", _bold_repl, text, flags=re.DOTALL)
    text = re.sub(r"<strong>(.*?)</strong>", _bold_repl, text, flags=re.DOTALL)
    text = re.sub(r"<i>(.*?)</i>", _italic_repl, text, flags=re.DOTALL)
    text = re.sub(r"<em>(.*?)</em>", _italic_repl, text, flags=re.DOTALL)

    # --- 3. 제목 ---
    def _heading(m: re.Match[str]) -> str:
        title = re.sub(r"\s+", " ", m.group(1).strip())
        return f"\n\n## {title}\n"

    text = re.sub(r"<h2>(.*?)</h2>", _heading, text, flags=re.DOTALL | re.IGNORECASE)

    # --- 4. 리스트 ---
    text = _convert_lists_md(text)

    # --- 5. 블록 태그 ---
    text = re.sub(r"<dt>(.*?)</dt>", lambda m: f"\n**{re.sub(r'<[^>]+>', '', m.group(1)).strip()}**", text, flags=re.DOTALL | re.IGNORECASE)
    text = re.sub(r"<dd>(.*?)</dd>", lambda m: f": {re.sub(r'<[^>]+>', '', m.group(1)).strip()}", text, flags=re.DOTALL | re.IGNORECASE)
    text = re.sub(r"<br\s*/?>", "\n", text, flags=re.IGNORECASE)
    text = re.sub(r"</?p>", "\n\n", text, flags=re.IGNORECASE)
    text = re.sub(r"</?ol>", "\n", text, flags=re.IGNORECASE)
    text = re.sub(r"</?dl>", "\n", text, flags=re.IGNORECASE)
    text = re.sub(r"</?blockquote>", "\n> ", text, flags=re.IGNORECASE)
    text = re.sub(r"<hr\s*/?>", "\n\n---\n\n", text, flags=re.IGNORECASE)

    # --- 6. 나머지 HTML 태그 제거 ---
    text = re.sub(r"</?[a-zA-Z][^>]*>", "", text)

    # --- 7. RST 크로스레퍼런스 → Markdown bold ---
    text = re.sub(r":rom:cls:`([^<`]+)\s*<[^>]+>`", lambda m: f"**{m.group(1).strip()}**", text)
    text = re.sub(r":rom:cls:`([^`]+)`", r"**\1**", text)
    text = re.sub(r":rom:attr:`([^`]+)`", r"`\1`", text)
    text = re.sub(r":rom:meth:`([^`]+)`", r"`\1`", text)
    text = re.sub(r":rom:evn?t:`([^`]+)`", r"**\1**", text)
    text = re.sub(r":rom:enum:`([^`]+)`", r"**\1**", text)

    # --- 8. HTML 엔티티 ---
    text = html.unescape(text)

    # --- 9. 공백 정리 ---
    text = re.sub(r"\n{3,}", "\n\n", text)
    text = "\n".join(line.rstrip() for line in text.split("\n"))
    text = text.strip()

    return text


def preprocess_kmd_rust(kmd: dict[str, Any]) -> dict[str, Any]:
    """kmd 딕셔너리의 모든 doc 필드를 Rust doc (Markdown)으로 변환."""
    result = copy.deepcopy(kmd)
    _convert_docs_rust(result)
    return result


def _convert_docs_rust(obj: Any) -> None:
    if isinstance(obj, dict):
        for key, value in obj.items():
            if key == "doc" and isinstance(value, str):
                obj[key] = doc_to_rustdoc(value)
            else:
                _convert_docs_rust(value)
    elif isinstance(obj, list):
        for item in obj:
            _convert_docs_rust(item)
