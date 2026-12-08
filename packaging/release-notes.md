Early version, for 64-bit Windows 10 (1809) or newer. Developed and tested on Windows 11.

Install or update, in PowerShell:

```powershell
irm https://raw.githubusercontent.com/ArthurEnsolarado/neuralterm/main/install.ps1 | iex
```

Nothing else needs to be installed. The programs are not digitally signed, so if you download the zip
with a browser Windows may warn you before running them.

New in 0.0.2: the `nhelp`, `donut`, `ne-render`, `ne-vt`, `ne-pty` and `ne-bench` commands (also
`ne-donut`, `ne-fetch` and `nbench`). `nhelp` lists them. The corner donut now hides while a
full-screen program is running.

---

Versão inicial, para Windows 10 (1809) ou mais novo, 64 bits. Desenvolvida e testada no Windows 11.
Para instalar ou atualizar, cole o comando acima no PowerShell. Não precisa instalar mais nada.

Novo na 0.0.2: os comandos `nhelp`, `donut`, `ne-render`, `ne-vt`, `ne-pty` e `ne-bench` (também
`ne-donut`, `ne-fetch` e `nbench`). O `nhelp` lista todos. A rosquinha do canto agora some enquanto um
programa de tela cheia está rodando.
