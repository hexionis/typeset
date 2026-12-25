**English** · [Türkçe](tr/admin.md)

# The admin panel

Buttons instead of files. The panel runs your site from the browser: write on the page itself, drop in pictures, change menus and settings, publish.

It has no database. Everything you do there ends up in the site's own files, so you can use the panel today and your favourite editor tomorrow.

![The panel's editor: the page as the site shows it, with its map on the left and the buttons above](images/admin-editor.png)

**On this page:** [Open it](#open-it) · [The screens](#the-screens) · [Write a page](#write-a-page) · [Publish](#publish) · [Undo](#undo) · [Shortcuts](#shortcuts) · [How it is protected](#how-it-is-protected) · [If something is wrong](#if-something-is-wrong)

## Open it

```sh
cd my-site
typeset admin
```

The browser opens. If not, use the link in the terminal; it looks like `http://127.0.0.1:1112/?key=…`. Leave the terminal open while you work, and press `Ctrl+C` when you are done.

- The key in the link is new each time. "The panel is locked" means: use the newest link.
- Your site is at <http://127.0.0.1:1111> meanwhile. You do not need `typeset dev`.
- You see drafts and future pages here. Your readers do not.
- Language and light or dark are in the menu at the top right.

Options: [`typeset admin`](commands.md#typeset-admin). From your phone: [the panel on a server](admin-server.md).

## The screens

| | What you do there |
|---|---|
| **Site** | See how things stand: what is waiting to be published, and what needs fixing, often with a button that fixes it |
| **Pages** | Find pages by the look of them, move them, translate them, give them a date. The tabs above hold the calendar, the tags and the trash |
| **Pictures** | Add pictures, describe them, see where they are used |
| **Look** | Choose a theme, try colours and fonts with your site beside you. The menus are here too: drag their entries into order |
| **Data** | Edit the tables in `data/`. With a [schema](data.md#schemas), mistakes show as you type |
| **Settings** | `site.toml` as a form or as text; npm packages and hooks |
| **Publish**, top right | Choose what goes out, and send it. Also the build report and the checks |

## Write a page

Press **New page**, or `N`, and give it a name. It begins as a draft. What opens is the page as your site shows it: click where you want to write, and write. You need no Typst for any of this.

- **Select some words** and a small bar appears: bold, italic, underline, colour, link, footnote and more. The same buttons are above the page.
- **Insert**, or `/` in an empty line, puts something in: a heading, a list, a coloured box, a picture, a table, code, a formula, a source. You can also drop or paste a picture onto the page.
- **Click a table or a picture** and its own settings open beside it.
- **Details** holds the title, date, tags, cover and address.
- **The map** on the left shows the whole page in small. Click to go there, drag a section to move it.
- **Notes** you write to yourself stand on the right. They are never published.
- **A mistake** is explained on the right, next to its place. If Typeset knows the cure, there is a button.

Whatever has no button is still there: **Typst** at the top shows the text itself, **Side by side** shows both. What you do not touch stays as it was, to the letter.

The page saves itself, except while there is a mistake. If the file was changed somewhere else in the meantime, you are asked which one to keep.

| Also at the top | |
|---|---|
| Phone, tablet, wide | the page in that width |
| **Original** | in a translation: the page it is translated from, beside yours |
| **⋯** | PDF, move, copy, translate, delete, its published versions, saving by itself on or off |

### Go back in time

The strip at the bottom has a bar for each time you worked on the page. Click one to see the page as it was, with what has changed. Take back one paragraph, or the whole page.

These versions are on your computer, in `.typeset/admin/history/`. The published ones are under **⋯**.

Ready? Open **Details**, switch **Draft** off and publish.

## Publish

The panel sends your changes to the site's git repository. Your server takes them from there, as set up in [Publishing](deploy.md).

Choose what goes and press the button:

1. **Check.** The site is built with only what you chose. If something is wrong, it stops here and nothing has happened.
2. **Note.** One line about what changed, for the history. The panel suggests one.
3. **Send.** Off to the repository.
4. **Server,** if you want: it is told that there is something new.

Good to know:

- Drafts, pages with mistakes and files that look secret (`.env`, `*.key`, `*.pem`) are never chosen for you.
- If the repository has something you do not, press **Take what is there** first. The panel never overwrites it.
- You can return to an **earlier release**. That is a new release itself; your files stay as they are, and the later changes wait.
- To bring back an older version of one page, open it and choose **⋯ → Its published versions**.
- Git cannot ask for a password here. If `git push` works in a terminal, it works in the panel.

### Telling a server

Some servers do not watch the repository. Press **Tell a server** and paste the address it gives you for this, its deploy webhook. In Coolify: your application, **Webhooks**, **Deploy Webhook**, and an API token.

That address is a secret. It stays in `.typeset/admin/secrets.toml`, which only you can read, never goes to git and is not shown again. `TYPESET_DEPLOY_HOOK` does the same.

## Undo

`Ctrl Z`, or the button in the notice at the bottom, takes back what you saved: deleting, moving, tags, settings. This works until you close the panel. Deleted pages and pictures wait in the trash until you empty it.

Two things cannot be undone, and you are asked first: emptying the trash, and removing a theme.

## Shortcuts

| Key | |
|---|---|
| `Ctrl K` | find or do anything: pages, words in them, screens, settings, actions |
| `N` | new page |
| `G`, then a letter | go to a screen: `S` Site, `P` Pages, `I` Pictures, `L` Look, `D` Data, `E` Settings, `T` Tags, `M` Menus, `U` Publish |
| `Ctrl Z` | undo the last action; while writing, the text |
| `Ctrl S` | save |
| `Ctrl B`, `Ctrl I`, `Ctrl U`, `Ctrl K` | bold, italic, underline, link for the words you selected |
| `/` in an empty line | put something in |
| `Esc`, then `Tab` | leave the text for the buttons |
| `Ctrl .`, `F8` | in the Typst text: fix this line, next mistake |
| `?` | all of them |

The letters follow the panel's language and rest while you type. You can switch them off in the `?` list.

## How it is protected

Whoever uses the panel can change your site and, through [hooks](extending.md), run programs on your computer. So:

- **Only this computer can open it.** Do not put it on the internet with a tunnel or proxy; it refuses requests under another name. For that there is a [version with a password](admin-server.md).
- **It needs the key** from the terminal. Do not pass the link on.
- **Other websites cannot use it,** nor show it inside themselves.
- **Your site's own scripts cannot see it.** The preview lives at another address.
- **It opens the site's files and nothing else.** `.git/`, `.typeset/`, `node_modules/`, hidden files and links that lead outside are closed.

Themes and packages are other people's programs. Install those you trust. More in the [security policy](../SECURITY.md).

The addresses the panel itself uses (`/api/v1/`) change without notice. Do not build on them.

## If something is wrong

| You see | Do this |
|---|---|
| "The panel is locked" | Open the newest link in the terminal |
| "The program does not answer" | The terminal was closed. Run `typeset admin` again |
| "This site is in no git repository" | Run `git init` in the site's folder and add a remote |
| "Git does not know your name" | Run the two commands on the screen, once |
| "The repository was not reached" | Try `git push` in a terminal. If it asks for a password, set up an SSH key or git's credential helper |

---

[← Publishing](deploy.md) · [The guide](README.md) · next: [The panel on a server →](admin-server.md)
