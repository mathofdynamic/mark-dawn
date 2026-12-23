# Writing in Markdown

Markdown is plain text with a few marks that say what each part *is*. It stays readable even before it is **rendered**, which is why it has lasted.

## The basics

Use one `#` for a title and two for a section. Leave a blank line between paragraphs. Links look like [this](https://commonmark.org), and `inline code` sits between backticks.

- Lists start with a dash
- They can nest
  - as deep as you need
- And they can hold ~~mistakes~~ corrections

1. Number steps when the order matters
2. Skip the numbers when it doesn’t

## Quotes and code

> A document should be readable as is, without looking like it has been marked up with tags.

```python
from pathlib import Path

def word_count(path: str) -> int:
    """Count the words in a file."""
    return len(Path(path).read_text(encoding="utf-8").split())

print(word_count("guide.md"))  # 214
```

## Tables

| Shortcut | What it does | Works in |
| :--- | :--- | :---: |
| Ctrl+E | Switch between reading and editing | Everywhere |
| Ctrl+P | Find a file, heading or command | Everywhere |
| Ctrl+K | Turn the selection into a link | Editing |

---

Use a component name like <Button> in a sentence and it stays text.

![A missing picture](nowhere.png)
