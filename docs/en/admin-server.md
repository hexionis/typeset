**English** · [Türkçe](../admin-server.md)

# The Panel on a Server

*[Türkçe →](../admin-server.md)*

The [admin panel](admin.md) normally opens only on your own computer. Put it on a server and you can manage the site from a phone or another computer as well: open its address in a browser and log in with your password.

The server holds a copy of the site's repository. The panel changes that copy; **Publish** pushes the changes to the repository, and the site goes live the way it always does.

## What you need

- A server that runs Docker (the steps below use Coolify).
- A git repository of the site (on GitHub, for example).
- Two subdomains of one domain: one for the panel (`panel.example.com`), one for the preview (`preview.example.com`). Both need HTTPS.
- An app on your phone that shows one-time codes: Aegis, 2FAS, Google Authenticator or your password manager.

## Setting it up in Coolify

1. **Add a resource:** **New Resource → Docker Compose Empty** in your project. Paste [deploy/admin/compose.yaml](../../deploy/admin/compose.yaml) into it.
2. **Fill in the variables** (**Environment Variables**):

   | Variable | Example |
   |---|---|
   | `SITE_REPOSITORY` | `git@github.com:you/your-site.git` |
   | `PANEL_ADDRESS` | `https://panel.example.com` |
   | `PREVIEW_ADDRESS` | `https://preview.example.com` |
   | `GIT_NAME`, `GIT_EMAIL` | The name and e-mail on what the panel publishes |

   If the site is in a folder of the repository, add `SITE_FOLDER` to the compose file.
3. **Set the domains** (**Domains**, service `panel`): `https://panel.example.com:1112` and `https://preview.example.com:1111`. The number is the container's port and is not part of the address. Behind a Cloudflare Tunnel, write both with `http://` ([why](deploy.md)); the addresses in step 2 stay `https://`.
4. **Start it and open the logs.** At its first start the panel makes a key and prints a line that begins with `ssh-ed25519 …`. Add it to the repository on GitHub: **Settings → Deploy keys → Add deploy key**, with **Allow write access** on. The panel tries again every half minute and gets the site by itself.
5. **Set your password** (**Terminal**):

   ```sh
   typeset-admin password
   ```

   Type a password of at least 12 characters, scan the square with the app on your phone and enter the 6 digits it shows.
6. Open `https://panel.example.com` and log in.

Whether the published site updates by itself depends on the webhook of the site's own Coolify resource ([Deployment](deploy.md)).

## Logging in and sessions

- The password and the code are asked together. A code works once.
- After three wrong tries the wait doubles each time (15 minutes at most). All unknown browsers share it; a browser you logged in with before is not affected.
- A session ends after three days without use, and after 14 days at the latest.
- **Settings → Sessions** lists the open sessions, with buttons to end them, and what happened: logins, wrong tries, files written and deleted, releases.
- If the session ends while you write, the text stays on the page: log in again with the link at the top and return to the tab.

**Lost the password or the phone?** Run the command of step 5 again. The new password replaces the old one, and all open sessions end.

## What is off on a server

So that a stolen session cannot run programs on the server, the panel there does not:

- run or change hooks (`[hooks]`). A site whose content comes from a hook looks incomplete in the preview.
- add npm packages, or install and update themes.
- write to files such as `package.json` and `Dockerfile`, or to script folders; only `content/`, `data/`, `assets/`, `static/`, `i18n/`, `templates/`, `themes/` and `site.toml` change.
- change the address that is told of a release; set `TYPESET_DEPLOY_HOOK` if you need one.

Do these on your computer and publish them. If you accept the risk, `command: --allow-programs` in the compose file turns all of it on.

## Security

- **Nothing shows without the login:** not the site's name, not the drafts. The preview's address asks for the same session and is closed to search engines.
- **HTTPS only:** the cookies are not sent otherwise, and a request that came by `http://` is refused.
- **The password is not kept**, only its hash (argon2id). The key of the codes and the sessions are under `/data/state`, in files only the panel can read, outside the site's folder; pages and scripts cannot reach them.
- **Keep no secrets in the site's folder** (such as `.env`): somebody in the panel could show its files on a page.
- If you back up `/data`, keep the backup secret too: the key that can write to your repository is in it.
- Login, sessions and access were reviewed against OWASP ASVS 5.0. Known gaps: the password is not looked up in lists of leaked ones, wrong tries are only logged, not reported to you, and there are no passkeys.

## Without Docker

```sh
typeset admin password --root /srv/site
typeset admin --root /srv/site --address https://panel.example.com --site-address https://preview.example.com
```

The panel listens at `127.0.0.1:1112` and the preview at `127.0.0.1:1111`; put a reverse proxy with HTTPS in front of them. For Caddy this is enough:

```text
panel.example.com {
	reverse_proxy 127.0.0.1:1112
}
preview.example.com {
	reverse_proxy 127.0.0.1:1111
}
```

Run the password command as the user that runs the panel: the login is in that user's `~/.local/state/typeset/admin/`.

## Troubleshooting

| You see | What to do |
|---|---|
| "This panel has no password yet" | Run the command of step 5. |
| "This address opens with HTTPS only" | Open it with `https://`. If it stays, the proxy forwards the request with `X-Forwarded-Proto: http`. |
| `this is not the panel's address` | `PANEL_ADDRESS` is not the address in the browser, or the ports of the two domains are swapped. |
| The code is always wrong | The clock of the phone or the server is off; a minute is enough. |
| The preview is empty | If the two addresses are not subdomains of one domain, the browser blocks the preview's cookie. |
