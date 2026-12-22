**English** · [Türkçe](../admin.md)

# The admin panel

The panel manages your site from the browser: write pages with a live preview, add pictures, change menus and settings, publish. It does what you would do in a terminal: it changes the site's own files (`.typ`, `site.toml`, `data/`) and has no database. You can use the panel today and your own editor tomorrow.

![The panel's editor: the text on the left, the live preview on the right](../images/admin-editor.png)

## Opening it

```sh
cd mysite
typeset admin
```

The panel opens in the browser. If it does not, open the link in the terminal (`http://127.0.0.1:1112/?key=…`). It runs as long as the terminal does; stop it with `Ctrl+C`.

- The key in the link unlocks the panel and is new each time it starts. If the panel says it is locked, open the new link.
- The site runs at <http://127.0.0.1:1111> at the same time; `typeset dev` is not needed.
- Drafts and future-dated pages are shown here, not on the published site.
- The language (Turkish, English) and light or dark are chosen at the foot of the window.

Flags: [Commands](commands.md#typeset-admin).

## Screens

| Screen | What it is for |
|---|---|
| **Overview** | The state of the site: what waits to be published, every page, what to correct. Most problems have a button that corrects them |
| **Content** | Find, filter, move, translate and schedule pages; deleted ones are in the trash |
| **Media** | Upload pictures, describe them, see where they are used |
| **Data** | The files of `data/` as tables; with a schema, errors show as you type |
| **Terms** | Rename, merge and delete tags; the pages are updated too |
| **Menus** | Order the menu of each language by dragging |
| **Appearance** | Choose a theme; change its colours and fonts with a live preview |
| **Settings** | `site.toml` as a form or as text; npm packages and hooks |
| **Publish** | Choose changes and send them; build report and checks |

## Writing a page

1. Press **New page** (or `N`), name it and choose where it goes. It opens as a draft.
2. Write on the left; the right shows the page as on the site. Nothing has to be saved for that.
3. The title, date, tags and cover are in the **Details** form, which leaves the rest of the text alone.
4. Buttons add pictures, links, tables, formulas, code and footnotes. Pictures can be dropped or pasted into the text.
5. Errors are written below their line. If the correction is known, there is a button for it (`Ctrl .`).

Pages are saved automatically, but not while they have errors. If the file was changed elsewhere meanwhile, it is not overwritten: you are asked which version stays.

When it is ready, clear **Draft** and publish.

## Publishing

The panel publishes with `git`: it sends the changes to the site's repository, and your server (Coolify, Netlify, GitHub Pages…) takes them from there. Setting up a server: [Deployment](deploy.md).

On the **Publish** screen, choose what goes and press the button. Four steps follow:

1. **Check:** the site is built with only what you chose. An error stops it here, and nothing has changed.
2. **Note:** what you chose becomes a commit; the history shows this note. The panel suggests one.
3. **Sending:** the commit is pushed.
4. **Server** (optional): the server is told to take the new version.

Good to know:

- Drafts, pages with errors and files whose names say they hold secrets (`.env`, `*.key`, `*.pem`) are not chosen by themselves.
- If the repository has changes that are not on this computer, they are not overwritten: press **Take what is there** first. Nothing is ever force-pushed.
- You can go back to an **earlier release**. That is a new release too, and your files on this computer stay as they are. Later changes wait to be published again.
- For an earlier version of one page, open **its history** at the foot of the editor.
- Git cannot ask for a password. If `git push` works in a terminal, it works in the panel.

### Telling a server

If your server does not follow the repository by itself, press **Tell a server** and paste its deploy webhook. In Coolify: the application → *Webhooks* → *Deploy Webhook*, with an API token. A `POST` request goes there after each release.

The address is a secret: it is kept in `.typeset/admin/secrets.toml` (readable only by you), never goes to git, and is not shown again. The environment variable `TYPESET_DEPLOY_HOOK` can be used instead.

## Undoing

Every saved change (deleting, moving, tagging, settings) can be undone from the notice at the foot or with `Ctrl Z`, until the panel is closed. Deleted pages and pictures stay in the trash (`.typeset/admin/trash/`) until you empty it; `typeset clean` leaves it alone.

What cannot be undone is asked first: emptying the trash and removing a theme.

## Shortcuts

| Key | What it does |
|---|---|
| `Ctrl K` | Find or do: pages, their texts, screens, settings, actions |
| `N` | New page |
| `G` and a letter | Goes to a screen: `O` Overview, `C` Content, `M` Media, `D` Data, `T` Terms, `N` Menus, `A` Appearance, `S` Settings, `P` Publish |
| `Ctrl Z` | Undo the last action (the text, while writing) |
| `Ctrl S`, `Ctrl .`, `F8` | Save, correct the error on the line, next error |
| `?` | All shortcuts |

The letters depend on the panel's language and do nothing while you type; the `?` list can turn them off.

## Security

Whoever can use the panel can change the site's files and, through hooks, run programs on your computer. So:

- **It opens only on this computer** (`127.0.0.1`). Other devices on the network cannot reach it, so do not expose it with a tunnel or a reverse proxy as it is: it refuses requests under another name. To use it from a phone or elsewhere, run it [on a server](admin-server.md), where it asks for a password.
- **It needs a key**, random at each start and shown only in the terminal; the browser is started with a separate key that works once. Do not share the link.
- **Other websites cannot use it.** Every request that changes something must come from the panel's own page and carry a second key of the session. The panel cannot be shown inside another site.
- **Your site's scripts cannot see it.** The preview runs at another address and cannot reach the panel's page.
- **Only the site's files open.** `.git/`, `.typeset/`, `node_modules/`, hidden files, anything outside the folder and links that lead out are closed.
- Themes and npm packages are other people's code; install only those you trust ([Security policy](../../SECURITY.md)).

The requests the panel makes (its API) are internal and change without notice; do not use them from other programs.

## Troubleshooting

| What you see | What to do |
|---|---|
| "The panel is locked" | Open the link in the terminal; an earlier one stops working when the panel restarts |
| "The program does not answer" | The terminal was closed; run `typeset admin` again |
| "This site is in no git repository" | Publishing needs one: `git init` in the site's folder, then a remote |
| "Git does not know your name" | Run the two commands on the screen once |
| "The repository was not reached" | Try `git push` in a terminal; if it asks for a password, set up an SSH key or git's credential helper |
