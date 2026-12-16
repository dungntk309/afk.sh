# Local development

Use Python 3.11 or later. All gameplay and CLI code is in afk_sh. Keep rendering separate from simulation and use an isolated AFK_HOME for manual play. Include migration coverage for save format changes.

```sh
python3 -m unittest discover -s tests -v
ruff check afk_sh tests tools
ruff format --check afk_sh tests tools
```

Run `python3 -m tools.web_gallery` to rebuild the interactive GitHub Pages preview in `docs/gallery.html`. The standalone CLI gallery is separate.

The demo renderer requires Pillow and a monospaced font. Set AFK_FONT and AFK_FALLBACK for systems without Menlo and SF Mono. Run `python3 -m tools.demo` from the project root. With setuptools and wheel installed, run `python3 -m tools.release` to produce the wheel, source archive and checksums. No command publishes artifacts. Distribution terms are undecided.
