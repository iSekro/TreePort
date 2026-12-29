# TreePort

**Will this branch check out on Windows?** Find conflicting Git paths before merging, even on a Linux runner.

[Guía en español](README.es.md) · [Report a problem](https://github.com/iSekro/TreePort/issues)

```console
$ treeport --demo
[device] "docs/AUX.txt"
  Rename the reserved device name, including its stem
[case] "src/app.rs" <> "src/App.rs"
  Give these entries distinct names even when ignoring case
TreePort | 4 paths | 2 findings
```

Git can store both files. A case-insensitive checkout can collapse them into one. TreePort reads Git’s path list without opening your source files or changing your working tree.

## Try it

With stable Rust and Git installed, run

```sh
cargo install --locked --git https://github.com/iSekro/TreePort.git treeport
treeport --demo
```

The demo intentionally exits with code 1. In your own repository, choose the snapshot to check.

| Command | Input |
| --- | --- |
| `treeport` | Entire index, including staged changes. Untracked files are excluded. |
| `treeport --rev HEAD` | Last commit, even in a bare repository |
| `treeport --rev origin/main --json` | Locally available remote-tracking branch, as JSON |
| `treeport --max-path 200` | Index with a relative path budget in UTF-16 units |
| `git ls-files -z \| treeport --stdin0` | NUL-delimited paths in a byte-preserving shell |

**Already stuck on checkout?** Clone with `git clone --no-checkout <url>`, enter the new directory and run `treeport --rev HEAD`. Ask the author to rename the conflicting paths on a filesystem that can represent both. For example, rename `AUX.txt` to `auxiliary.txt` and give the two Rust files distinct stems.

## Use in CI

After checkout on a Linux runner with Rust installed, run the install command above, then `treeport --rev HEAD`. Pin the installation with `--rev <reviewed-commit>` for repeatable builds.

- **0** means no findings under the selected rules.
- **1** means the report contains findings.
- **2** means invalid arguments, input or a Git error.

JSON contains a unique path count and an array of issues. Each issue includes `rule`, `path`, `hint` and, for collisions, `other`.

## Coverage and limits

Checks reserved device stems, forbidden characters, trailing dots and spaces, components over 255 UTF-16 units, non-UTF-8 names, case collisions and file/directory conflicts. A shared directory is checked once. Unicode lowercasing approximates case-insensitive lookup. Directory casing differences are flagged even when files could coexist. The optional budget excludes your checkout root. Filesystem settings, short names, symlink targets and submodule contents remain outside the scan.

References include [Windows naming rules](https://learn.microsoft.com/en-us/windows/win32/fileio/naming-a-file) and [Git ls-tree](https://git-scm.com/docs/git-ls-tree).

## Development

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

For a new rule, include a failing path and a similar valid path. Please use synthetic examples in public issues.
