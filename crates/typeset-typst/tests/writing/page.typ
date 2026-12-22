#metadata((title: "Everything")) <frontmatter>
#set text(lang: "tr")
#set heading(numbering: "1.")

// A note to myself.

= Head #emph[two] <first>

Plain words -- with *strong*, _emph_ and *_both_*,
on two lines... An "İğüş" quote, `code`, $x^2$ and #footnote[a note].

A #underline[line], #strike[gone], #highlight[seen], #highlight(fill: rgb("#ffee00"))[yellow],
#text(fill: rgb("#ff0000"))[red], H#sub[2]O, x#super[2], #smallcaps[Small] and #text(size: 1.25em)[big].

See https://typst.app, #link("https://typst.app")[Typst], #link(<first>)[above] and @first. \
A new line, #unknown(1)[kept].

- One
- Two

  More of two.
  + Inner
- *Three* four

/ Term: What it means.
/ Other: *Too*.

#quote(block: true)[
  First.

  Second.
]

```rust
fn main() {}
```

$ a / b $ <eq>

#figure(image("a.png"), caption: [Cap]) <fig>

#table(columns: 2, [a], [b])
