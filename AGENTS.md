# Documentation and localization

English is the default language of Sunflow Light. Keep Brazilian Portuguese complete.
Update both members of each pair in the same commit, including captions, alt text,
examples, limitations and setup instructions.

| English | Português |
| --- | --- |
| README.md | README.pt-BR.md |
| docs/gallery.md | docs/galeria.md |
| docs/menger-tunnel.md | docs/menger-tunel.md |
| docs/bestiary.md | docs/bestiario.md |

- Link each page to its translation near the title. Keep the Portuguese paths and
  gallery section IDs stable because published Postbit articles link to them.
- Share image files, scenes and runnable commands. Translate prose and comments.
  Keep actual flags, paths, scene names and identifiers intact.
- For the local gallery, Maré and bestiary, use English HTML with Portuguese
  `data-pt` attributes and the helpers in `docs/3d/language.js`. Keep accessible
  names, dynamic messages, numbers and species descriptions in both languages.
- Run `python3 tools/check-docs.py` and `node --test docs/3d/fauna/*.test.mjs`.
  Verify both languages in a browser after UI changes.
