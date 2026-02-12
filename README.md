<p align="center">
  <img src="logo.svg" alt="comsg" width="320">
</p>

<p align="center">
  <a href="https://github.com/lourenc/comsg/actions/workflows/ci.yml"><img src="https://github.com/lourenc/comsg/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://github.com/lourenc/comsg/actions/workflows/release.yml"><img src="https://github.com/lourenc/comsg/actions/workflows/release.yml/badge.svg" alt="Release"></a>
</p>

Generate commit messages from staged git diffs using OpenAI or Anthropic.

## Install

Download the latest binary from [Releases](https://github.com/lourenc/comsg/releases), or build from source:

```bash
cargo install --git https://github.com/lourenc/comsg
```

## Setup

Set an API key in your environment:

```bash
# OpenAI (default provider)
export OPENAI_API_KEY="sk-..."

# or Anthropic
export ANTHROPIC_API_KEY="sk-ant-..."
```

## Usage

Stage some changes and run:

```bash
comsg
```

That's it. It reads your staged diff and prints a commit message.

### Options

```
-p, --provider <openai|anthropic>   AI provider (default: openai)
-m, --model <MODEL>                 Model override
-n, --number <N>                    Number of suggestions (default: 1)
```

### Examples

```bash
# Generate a single commit message
comsg

# Get 5 suggestions to pick from
comsg -n 5

# Use Anthropic instead of OpenAI
comsg -p anthropic

# Pipe a diff directly
git diff --staged | comsg

# One-liner commit
git commit -m "$(comsg)"
```

## Integrations

### Git alias

```gitconfig
# ~/.gitconfig
[alias]
    cm = "!comsg"
```

Then just `git cm`.

### lazygit

```yaml
# ~/.config/lazygit/config.yml
customCommands:
  - key: "C"
    context: "files"
    command: "git commit -m \"$(comsg)\""
    subprocess: true
```

### prepare-commit-msg hook

```bash
#!/bin/bash
if [ "$2" = "" ]; then
    MSG=$(comsg 2>/dev/null)
    [ $? -eq 0 ] && [ -n "$MSG" ] && echo "$MSG" > "$1"
fi
```

## Default models

| Provider  | Model                        |
|-----------|------------------------------|
| OpenAI    | `gpt-4o`                     |
| Anthropic | `claude-sonnet-4-20250514` |

Override with `-m`:

```bash
comsg -m gpt-4o-mini
comsg -p anthropic -m claude-haiku-4-20250514
```

## License

MIT
