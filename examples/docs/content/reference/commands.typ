#metadata((
  title: "Commands",
  summary: "What you can type.",
  weight: 20,
  translation_key: "commands",
))<frontmatter>

#import "@typeset/web:0.1.0": data-file

#table(
  columns: (auto, 1fr),
  table.header([Command], [What it does]),
  ..data-file("commands").items.map(it => (raw(it.name), it.en)).flatten(),
)

This table comes from `data/commands.toml`, which both languages of this site share. `typeset <command> --help` tells more about each.

= Useful options

#table(
  columns: (auto, 1fr),
  table.header([Option], [What it does]),
  [`--strict`], [warnings count as mistakes],
  [`--offline`], [nothing is downloaded],
  [`--env <name>`], [uses the profile `[env.<name>]`],
  [`--no-hooks`], [leaves your own programs out],
  [`--report`], [shows how much script each page loads],
  [`--format json`], [the result for other programs],
)

= When it ends

#table(
  columns: (auto, 1fr),
  table.header([Code], [What it means]),
  [`0`], [all is well],
  [`1`], [the build failed, or had warnings with `--strict`],
  [`2`], [a mistake in the settings or in what you typed],
)

Every command and option: #link("https://github.com/hexionis/typeset/blob/main/docs/commands.md")[commands].
