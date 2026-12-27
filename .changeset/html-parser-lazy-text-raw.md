---
swc_core: patch
swc_html_parser: patch
---

perf(html/parser): lazily allocate raw text buffer and drop eager 64B capacity
