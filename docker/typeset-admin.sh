#!/bin/sh
# The admin panel on a server: `typeset-admin` in the image of typeset.
# See docs/admin-server.md.
#
#   typeset-admin            gets the site from its repository, serves the panel
#   typeset-admin password   sets the password and the one-time codes
#
# SITE_REPOSITORY   the site's git repository (git@github.com:name/site.git)
# SITE_FOLDER       the site's folder in it, if that is not the whole of it
# PANEL_ADDRESS     https://panel.example.com    (port 1112 of the container)
# PREVIEW_ADDRESS   https://preview.example.com  (port 1111)
# GIT_NAME, GIT_EMAIL   who the panel's commits are by
#
# /data is kept: the site's copy, the key for the repository, the login.
set -eu

data=${DATA:-/data}
site=$data/repository
key=$data/ssh/id_ed25519
export HOME="$data/home" XDG_STATE_HOME="$data/state" XDG_CACHE_HOME="$data/cache"
mkdir -p "$HOME"
root=$site/${SITE_FOLDER:-.}

if [ "${1:-}" = password ]; then
    [ -d "$root" ] || { echo "the site is not here yet; see the log of the container" >&2; exit 1; }
    exec typeset admin password --root "$root"
fi

for name in SITE_REPOSITORY PANEL_ADDRESS PREVIEW_ADDRESS GIT_NAME GIT_EMAIL; do
    eval "[ -n \"\${$name:-}\" ]" || { echo "set $name" >&2; exit 1; }
done

if [ ! -f "$key" ]; then
    mkdir -p -m 700 "$data/ssh"
    ssh-keygen -q -t ed25519 -N '' -C "typeset panel" -f "$key"
fi
export GIT_SSH_COMMAND="ssh -i $key -o IdentitiesOnly=yes -o BatchMode=yes \
-o StrictHostKeyChecking=accept-new -o UserKnownHostsFile=$data/ssh/known_hosts"
export GIT_TERMINAL_PROMPT=0

until [ -d "$site/.git" ] || git clone --quiet "$SITE_REPOSITORY" "$site"; do
    echo
    echo "The repository does not let the panel in yet. Add this key to it, with write"
    echo "access (GitHub: Settings > Deploy keys > Add deploy key):"
    echo
    cat "$key.pub"
    echo
    echo "Trying again in 30 seconds."
    sleep 30
done
git -C "$site" config user.name "$GIT_NAME"
git -C "$site" config user.email "$GIT_EMAIL"
# What was published elsewhere meanwhile; the panel asks for the rest.
git -C "$site" pull --quiet --ff-only || echo "could not take in what is new; see the panel" >&2

if [ -f "$root/package.json" ]; then
    # `env`: a shell can have a `typeset` of its own.
    env typeset install --root "$root" || echo "the npm packages were not installed" >&2
fi
if ! ls "$data"/state/typeset/admin/*/login.toml > /dev/null 2>&1; then
    echo "Nobody can come in yet: run \`typeset-admin password\` in this container's terminal."
fi
exec typeset admin --root "$root" --host 0.0.0.0 \
    --address "$PANEL_ADDRESS" --site-address "$PREVIEW_ADDRESS" "$@"
