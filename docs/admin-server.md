**English** · [Türkçe](tr/admin-server.md)

# The panel on a server

Write from your phone on the train. On a server, the [admin panel](admin.md) has an address of its own and asks for your password.

It keeps a copy of your site's repository. You change that copy; **Publish** sends the changes home, and your site goes live the way it always does.

**On this page:** [You need](#you-need) · [Set it up on Coolify](#set-it-up-on-coolify) · [Logging in](#logging-in) · [What is switched off](#what-is-switched-off) · [Security](#security) · [Without Docker](#without-docker) · [If something is wrong](#if-something-is-wrong)

## You need

- a server with Docker; the steps below are for Coolify,
- your site in a git repository, on GitHub for example,
- two addresses under one domain, both with HTTPS: `panel.example.com` for the panel, `preview.example.com` for the preview,
- an app on your phone that shows one-time codes: Aegis, 2FAS, Google Authenticator, or your password manager.

## Set it up on Coolify

**1. Add it.** In your project: **New Resource → Docker Compose Empty**. Paste [`deploy/admin/compose.yaml`](../deploy/admin/compose.yaml).

**2. Fill in** the **Environment Variables**:

| | For example |
|---|---|
| `SITE_REPOSITORY` | `git@github.com:you/your-site.git` |
| `PANEL_ADDRESS` | `https://panel.example.com` |
| `PREVIEW_ADDRESS` | `https://preview.example.com` |
| `GIT_NAME`, `GIT_EMAIL` | who the changes are from. In a public repository, everybody can read this |

If the site is in a folder of the repository, add `SITE_FOLDER` to the compose file.

**3. Set the Domains** of the service `panel`: `https://panel.example.com:1112` and `https://preview.example.com:1111`. The numbers say which door in the container is meant; nobody types them. Behind a Cloudflare tunnel, write both with `http://` here ([why](deploy.md#on-coolify)), but leave step 2 at `https://`.

**4. Start it and let it into the repository.** The log shows a line that begins with `ssh-ed25519 …`. On GitHub, in your site's repository: **Settings → Deploy keys → Add deploy key**. Paste the line and tick **Allow write access**. Within half a minute the panel fetches the site.

**5. Choose your password** in the **Terminal**:

```sh
typeset-admin password
```

At least 12 characters. Scan the square with your phone's app and type the six digits it shows.

**6. Open** `https://panel.example.com` and log in.

That the published site follows by itself is the job of its own Coolify resource and its webhook: [Publishing](deploy.md#on-coolify).

## Logging in

- Password and code are asked together. Each code works once.
- After three wrong tries you wait, twice as long each time, up to 15 minutes. A browser you have logged in with before does not wait for the mistakes of strangers.
- You stay logged in for three days without using it, and for 14 days at most.
- **Settings → Sessions** shows where you are logged in and lets you end it, and lists what happened: logins, wrong tries, files, releases.
- If it ends while you write, your text stays on the page. Log in through the link at the top and go back to the tab.

**Lost the password or the phone?** Do step 5 again. The old password and all sessions are gone then.

## A new version, or a new start

**A new version** comes when you restart the resource (**Restart**).

**Is `/data` lost, or do you move to another server?** Do steps 4 and 5 again. The panel gets the site from its repository and makes a new key; delete the old one from the repository's deploy keys.

- What was published is all there.
- Gone are changes you had not published, earlier versions of pages, notes in the margin, the password and the sessions. Publish often, or back up `/data`.

## What is switched off

Somebody who steals your session should not get to run programs on your server. So here the panel does not

- run or change hooks. If your content comes from a hook, the preview looks incomplete,
- add npm packages, or install and upgrade themes,
- touch anything but `content/`, `data/`, `assets/`, `static/`, `i18n/`, `templates/`, `themes/` and `site.toml`, and no folders with scripts,
- change the address that is told about releases. Set `TYPESET_DEPLOY_HOOK` instead.

Do these things on your computer and publish them. If you accept the risk, `command: --allow-programs` in the compose file switches them on.

## Security

- **Without logging in, you see nothing,** not even the site's name. The preview asks too, and search engines are kept out.
- **HTTPS only.** Anything else is refused.
- **Your password is not stored,** only a value that cannot be turned back (argon2id). That, the codes' key and the sessions are in `/data/state`, out of reach of your pages and scripts.
- **Keep secrets out of the site's folder.** Whoever is in the panel could put any file there on a page.
- **Backups of `/data` are secret too.** The key to your repository is in them.
- The login was checked against OWASP ASVS 5.0. What is still missing: your password is not compared with lists of stolen ones, wrong tries are written down but you are not told, and there are no passkeys.

## Without Docker

```sh
typeset admin password --root /srv/site
typeset admin --root /srv/site --address https://panel.example.com --site-address https://preview.example.com
```

Put a proxy with HTTPS in front. For Caddy:

```text
panel.example.com {
	reverse_proxy 127.0.0.1:1112
}
preview.example.com {
	reverse_proxy 127.0.0.1:1111
}
```

Run both commands as the same user. The login is kept in that user's `~/.local/state/typeset/admin/`.

## If something is wrong

| You see | Do this |
|---|---|
| "This panel has no password yet" | Step 5 |
| "This address opens with HTTPS only" | Use `https://`. If you do, the proxy is passing on `X-Forwarded-Proto: http` |
| `this is not the panel's address` | `PANEL_ADDRESS` is not what your browser shows, or the ports in step 3 are swapped |
| the code is always wrong | The clock of the phone or the server is off. One minute is enough |
| the preview is empty | Both addresses have to be under one domain, or the browser keeps the login from the preview |

---

[← The admin panel](admin.md) · [The guide](README.md) · next: [Commands →](commands.md)
