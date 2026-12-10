---
git: 2.55.0
---

[//]: # ( cSpell: ignore conflictstyle gitdir gpgsign safecrlf zdiff3 )

# `git`

## Configuration

### General

A general `.gitconfig` in your home directory could look like this:

```ini
# -----------------------------------------------
# ----  GitConfig  ------------------------------
# ----  https://git-scm.com/docs/git-config  ----
# -----------------------------------------------

[core]
    autocrlf = input
    safecrlf = true
    eol = lf

[init]
    defaultBranch = main

[merge]
    conflictStyle = zdiff3

[push]
    autoSetupRemote = true
    default = simple

[filter "lfs"]
    clean = git-lfs clean -- %f
    smudge = git-lfs smudge -- %f
    process = git-lfs filter-process
    required = true
```

### Use `delta` as a Pager

```ini
[core]
    pager = delta

[interactive]
    diffFilter = delta --color-only

[delta]
    line-numbers = true
    true-color = auto
    hyperlinks = true
```

### Signing Commits

```ini
[commit]
    gpgsign = true

[gpg]
    format = ssh

[user]
    signingKey = key::<YOUR SSH PUBLIC KEY>

[gpg "ssh"]
    allowedSignersFile = ~/<PATH TO FILE>
```

An `allowedSignersFile` looks (roughly) like this:

```txt
<YOUR E-MAIL ADDRESS> <YOUR SSH PUBLIC KEY>
```

### User-Specific Settings

If you maintain projects on different platforms and different users, you can conditionally enable them:

```ini
# -----------------------------------------------
# ----  User-Specific Settings  -----------------
# -----------------------------------------------

# default configuration
[user]
    name = ...
    email = ...
    signingKey = ...

[includeIf "gitdir:**/git/hub/"]
    path = .gitconfig.github.ini

[includeIf "gitdir:**/git/forgejo/"]
    path = .gitconfig.forgejo.ini

[includeIf "gitdir:**/git/ea/"]
    path = .gitconfig.gitlab.ini
```

And create the corresponding files (e.g., `~/.gitconfig.github.ini`):

```ini
[user]
    name = ...
    email = ...
    signingKey = ...

[gpg "ssh"]
    allowedSignersFile = ...

[url "ssh://git@github.com"]
    insteadOf = https://github.com

# If you use the GitHub CLI, you may also
# uncomment the following settings:
#[credential "https://github.com"]
#    helper =
#    helper = !/usr/bin/gh auth git-credential
#[credential "https://gist.github.com"]
#    helper =
#    helper = !/usr/bin/gh auth git-credential
```

> [!WARNING]
>
> Always specify a default configuration if you are working with Remote Development. When in remote targets, other files next to `.gitconfig` are very likely not "forwarded" properly.
