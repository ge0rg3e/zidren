# Zidren for VS Code

Open a .zidren file to enable syntax highlighting and snippets. Try zstate, zprop, zbind, zgroup, zslot, zfragment,
zif, zelseif, zeach, zeachindex, zclass, zhead or zform. Install the Zidren CLI from the same checkout and
put it on PATH to enable compiler diagnostics, completions, hover information,
document symbols and Go to Definition.

The extension runs zidren lsp over standard input and output. It reads component
declarations from app/components under the nearest zidren.toml.
