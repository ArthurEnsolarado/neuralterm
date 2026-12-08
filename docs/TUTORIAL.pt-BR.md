# Tutorial do neuralterm

[English](TUTORIAL.md) · [Voltar ao README](../README.pt-BR.md)

## 1. Terminal não é shell

São dois programas diferentes:

- A **shell** (PowerShell, `cmd`, bash...) lê os comandos e executa.
- O **terminal** é a janela. Ele manda suas teclas pra shell e desenha o que a shell responde.

O neuralterm é só o terminal. Os comandos, e quais existem, vêm da shell. Digite `cmd` ou
`powershell` dentro dele pra trocar.

**Só quer usar?** O [comando de instalação](../README.pt-BR.md#instalar) basta. Os próximos passos são pra
compilar a partir do código.

## 2. Instalar as ferramentas

### Windows

Rode uma linha de cada vez no PowerShell. O Windows pode pedir permissão.

```powershell
winget install --id Git.Git -e
```

```powershell
winget install --id Microsoft.VisualStudio.BuildTools -e --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

```powershell
winget install --id Rustlang.Rustup -e
```

Feche o PowerShell e abra de novo, pra ele achar os programas novos.

### Linux

Instale Git, um compilador C e o [rustup](https://rustup.rs) pelas ferramentas da sua distribuição.
Também precisa de uma fonte monoespaçada (DejaVu Sans Mono ou Liberation Mono).

## 3. Baixar o código e rodar

```sh
git clone https://github.com/ArthurEnsolarado/neuralterm.git
```

```sh
cd neuralterm
```

```sh
cargo build --release
```

A primeira compilação baixa e compila todas as dependências, por isso demora vários minutos.
As próximas compilam só o que mudou.

Isso cria quatro programas em `target/release`: `neuralterm` (o terminal), `nfetch`, `ne-bench` e
`ne-tools`, que guarda os outros comandos (`ne-tools help`, `ne-tools donut`...). No Windows:

```powershell
.\target\release\neuralterm.exe
```

### Colocar no Menu Iniciar do Windows

Isto copia os programas pra sua pasta de usuário, um arquivo por comando, e cria um atalho. Rode na
pasta do projeto, com o neuralterm fechado.

```powershell
powershell -ExecutionPolicy Bypass -File packaging\package.ps1
$d = "$env:LOCALAPPDATA\Programs\neuralterm"
New-Item -ItemType Directory -Force $d | Out-Null
Copy-Item dist\files\* $d -Force
$s = (New-Object -ComObject WScript.Shell).CreateShortcut("$env:APPDATA\Microsoft\Windows\Start Menu\Programs\neuralterm.lnk")
$s.TargetPath = "$d\neuralterm.exe"
$s.WorkingDirectory = $env:USERPROFILE
$s.Save()
```

Depois procure "neuralterm" no Menu Iniciar. Clique com o botão direito pra fixar na barra de tarefas.

## 4. Usar

Digite comandos como em qualquer terminal. Fechar a janela encerra a shell, e `exit` fecha a janela.

A janela não tem barra de título própria. Os três botões no canto de cima minimizam, maximizam e fecham.

| Para | Faça isto |
|---|---|
| Mover a janela | Arraste a faixa vazia do topo, ou Alt+arraste em qualquer lugar |
| Maximizar / voltar | Dois cliques na faixa do topo, o botão quadrado, ou Ctrl+Shift+Enter |
| Redimensionar | Arraste qualquer borda ou canto |
| Minimizar / fechar | Ctrl+Shift+M / Ctrl+Shift+W |
| Janela nova | Ctrl+Shift+N |
| Copiar | Selecione e use Ctrl+C, Ctrl+Shift+C ou o botão direito |
| Colar | Ctrl+V, Ctrl+Shift+V, Shift+Insert ou botão direito |
| Aumentar / diminuir a letra | Ctrl+roda do mouse, ou Ctrl+= e Ctrl+- (Ctrl+0 volta ao normal) |
| Mostrar / esconder a rosquinha | Ctrl+Shift+D |
| Rolar o histórico | Roda do mouse, Shift+PageUp/PageDown/Home/End |
| Selecionar trecho / palavra / linha | Arraste / dois cliques / três cliques |
| Abrir um link | Ctrl+clique |

Ctrl+C só copia quando há algo selecionado; sem seleção, ele interrompe o programa como sempre. Como o
Ctrl+V cola, os programas não recebem essa tecla. Digitar volta pro fim do histórico.

Pra copiar mais do que cabe na tela, comece a selecionar e arraste pra cima do texto (ou pra baixo):
ele rola enquanto você segura o botão, mais rápido quanto mais longe.

Quando um programa pede o mouse (um editor ou gerenciador de arquivos, por exemplo), os cliques vão
pra ele. Segure Shift pra selecionar texto.

![Histórico e seleção](screenshots/history.png)

### O que acontece quando abre

O neuralterm abre a sua shell e roda o `nfetch` nela. No PowerShell, também faz o Tab abrir um menu de
opções (seu perfil é carregado normalmente). Se for aberto de dentro de uma pasta de sistema do
Windows, como alguns atalhos fazem, ele começa na sua pasta de usuário. A pasta onde está o
`neuralterm` entra no fim do `PATH` da shell, pra você poder digitar o `nfetch` e os outros comandos em
qualquer lugar. Digite `nhelp` pra ver todos, ou leia [o que cada um faz](../README.pt-BR.md#comandos).

![Completando com Tab](screenshots/typing.png)

| Abrir com | Efeito |
|---|---|
| `--no-fetch` | Não roda o `nfetch` |
| `--no-donut` | Começa sem a rosquinha |
| `--donut-always` | A rosquinha continua girando com a janela sem foco |
| `-e <programa> [argumentos...]` | Roda um programa no lugar da shell. Tem que vir por último |

### nfetch

![nfetch com valores inventados](screenshots/fetch.png)

Mostra sistema, máquina, tempo ligado, shell, tela, processador, vídeo, memória, disco, bateria e mais,
ao lado do logo. Tudo é lido do seu próprio computador e não é enviado a lugar nenhum, mas inclui seu
nome de usuário e o nome do computador: antes de compartilhar um print, use `--sample`.

| Opção | Efeito |
|---|---|
| `--no-logo` | Só as informações |
| `--json` | Saída pra outros programas |
| `--lang en` ou `--lang pt` | Idioma dos nomes (o do sistema, se não disser) |
| `--sample` | Valores inventados, pra prints |

### A rosquinha

Um anel girando em 3D desenhado com letras, no canto de baixo, atrás do texto. É uma brincadeira famosa
entre programadores, escrita primeiro como `donut.c` por Andy Sloane. Ela só gira com a janela em foco,
e é a única coisa que usa o processador enquanto você não faz nada: Ctrl+Shift+D desliga. Ela some
enquanto um programa de tela cheia, como um editor, está rodando. O comando `donut` mostra uma do
tamanho da janela, até você apertar uma tecla.

Pra rodar um programa específico no lugar da shell:

```powershell
.\target\release\neuralterm.exe -e cmd.exe
```

Programas abertos dentro do neuralterm reconhecem ele por estas variáveis:

| Variável | Valor |
|---|---|
| `TERM_PROGRAM` | `neuralterm` |
| `NEURALTERM` | `1` |
| `NEURALTERM_PID`, `NEURALTERM_FONT`, `NEURALTERM_SHELL` | Usadas pelo `nfetch` |
| `COLORTERM` | `truecolor` |
| `TERM` (só no Linux) | `xterm-256color` |

### Fontes

A fonte principal é a primeira encontrada:

- Windows: JetBrains Mono, Cascadia Mono, Consolas, Courier New.
- Linux: JetBrains Mono, DejaVu Sans Mono, Liberation Mono.

A [JetBrains Mono](https://www.jetbrains.com/lp/mono/) é grátis. Instale e o neuralterm passa a usar
na próxima vez que abrir. Letras que faltam na fonte principal vêm de outras fontes do sistema.
## 5. Como funciona

### Da tecla até a letra na tela

```mermaid
flowchart LR
    K[Tecla] --> E[neuralterm: tecla vira bytes]
    E --> P[Pseudoterminal]
    P --> S[Shell]
    S --> P
    P --> IO[Thread de IO]
    IO --> V[ne-vt: interpretador e grade]
    V -- acorda --> UI[Thread da janela]
    UI --> R[ne-render: pinta o que mudou]
    R --> W[Janela]
```

1. A janela recebe a tecla. O arquivo `neuralterm/src/keys.rs` transforma em bytes: Enter vira
   `\r`, Ctrl+C vira o byte 3, seta pra cima vira `ESC [ A`.
2. Os bytes entram no **pseudoterminal**: ConPTY no Windows, `openpty` no Linux. Pra shell, parece
   um terminal de verdade.
3. O terminal não desenha o que você digitou. Quem devolve é a shell (o "eco").
4. Uma **thread de IO** separada lê a saída da shell e entrega ao interpretador, que entende as
   sequências de controle e atualiza uma grade de células.
5. A thread de IO acorda a janela. Uma enxurrada de texto deixa só um redesenho na fila, e os
   quadros são desenhados no máximo a cada 8 ms.
6. A thread da janela copia a parte visível da grade, já com todas as cores definidas, e o pintor
   atualiza os pixels.

### Desenhar texto

Na primeira vez que uma letra aparece, o `swash` transforma o contorno dela numa figurinha em tons de
cinza, que fica guardada na memória. Desenhar a letra de novo é só misturar a figurinha na cor da célula.

O pintor lembra o que está na tela. A cada quadro ele compara a grade nova com a antiga, repinta só as
colunas que mudaram em cada linha e avisa o sistema quais retângulos atualizar. Digitar uma letra
repinta poucas células, não a janela. Mesmo assim, a imagem inteira é mandada de novo quando o Windows
pede, e no máximo uma vez por segundo enquanto desenha, caso o sistema a tenha perdido sem avisar.

Bordas (`─ │ ╭ ╬`), blocos (`█ ▒ ▌`) e setas de prompt são desenhados pelo próprio programa em vez de
vir da fonte, então os vizinhos sempre se encostam.

Não precisa de placa de vídeo: tudo é pintado pela CPU.

### Não fazer nada, gastando pouco

O laço de eventos dorme até o sistema entregar um evento. Só existem relógios enquanto algo se mexe: o
piscar da borda no "bell", a marca de posição da rolagem, uma seleção arrastada além da borda e a
rosquinha (20 quadros por segundo). Com a rosquinha desligada, uma janela parada não faz nada.

### Redimensionar

A shell fica sabendo do tamanho novo quando a janela para de mudar. No Windows, o ConPTY então redesenha
a tela inteira dele, e nunca traz linhas antigas de volta do histórico. O neuralterm faz igual: a linha
do topo continua no topo, e numa janela maior o espaço livre aparece embaixo. Role pra cima pra ver o
que veio antes. Sem isso, o redesenho cairia em cima das linhas antigas e apagaria elas.

### Abrir e fechar

- A janela fica escondida até o primeiro quadro ficar pronto, pra não piscar branco.
- No Windows, o ConPTY pergunta onde está o cursor e espera a resposta antes de continuar. Quem
  responde é o `ne-vt`.
- Quando a shell termina, a janela fecha.

### Escolhas de segurança

- Programas não conseguem ler nem escrever na área de transferência sozinhos (a sequência OSC 52 é ignorada).
- Texto colado tem os caracteres de controle removidos, então não leva comandos escondidos pro terminal.
- Só links `http`, `https` e `mailto` podem ser abertos, e só com Ctrl+clique.
## 6. Mudar o código

Antes de enviar uma mudança, estes três precisam passar:

```sh
cargo fmt --all
```

```sh
cargo clippy --workspace --all-targets -- -D warnings
```

```sh
cargo test --workspace
```

Depois:

```sh
git add -A
```

```sh
git commit -m "Descreva a mudança"
```

```sh
git push
```

Cada envio (push) liga o GitHub Actions (`.github/workflows/ci.yml`), que confere o formato, analisa,
testa e compila no Windows e no Linux. O resultado aparece na aba **Actions** do repositório.

Pra publicar uma versão nova, mude o `version` no `Cargo.toml` da raiz, rode `cargo build`, salve o
`Cargo.toml` e o `Cargo.lock` num commit, envie, e depois envie uma etiqueta (tag) com o mesmo número:

```sh
git tag v0.0.2
```

```sh
git push origin v0.0.2
```

A etiqueta liga o `.github/workflows/release.yml`, que testa, monta o zip com `packaging/package.ps1` e
publica. O comando de instalação sempre pega a última.

## 7. Medir

```sh
cargo build --release
```

```sh
cargo run --release -p ne-bench
```

O `ne-bench` mostra duas tabelas. A primeira abre o neuralterm algumas vezes e mede memória e CPU
parado (com e sem a rosquinha), memória com o histórico cheio e o tempo pra imprimir um arquivo grande.
A segunda cronometra só o pintor, sem janela. Não mexa nas janelas enquanto ele roda.
Opções: `--seconds 30`, `--settle 10`.

"Working set" conta toda a memória do programa que está na RAM, inclusive partes divididas com outros
programas. A coluna "Memória" do Gerenciador de Tarefas mostra só a parte exclusiva, por isso é menor.
A shell é um processo separado e não entra na conta.
## 8. Se der problema

| Problema | O que ver |
|---|---|
| `linker 'link.exe' not found` | Instale o Visual Studio Build Tools (passo 2) |
| `cargo` não é reconhecido | Feche e abra o terminal depois de instalar o Rust |
| A janela não aparece | Rode sem `--release` (`cargo run -p neuralterm`) pra ver a mensagem de erro |
| `no monospaced system font found` | Instale uma das fontes citadas em "Fontes" |
| Uma letra aparece como quadrado | Nenhuma fonte instalada que o neuralterm consulta tem essa letra |
| Copiar não faz nada | Selecione o texto antes, depois aperte Ctrl+C ou o botão direito |
| A janela fica branca, só com alguns pedaços pintados | Atualize para a 0.0.3 ou mais nova com o comando de instalação |
| `nfetch` não é reconhecido | Compile tudo com `cargo build --release`, não só o terminal |
| `nhelp`, `donut` ou `ne-vt` não é reconhecido | Rode o comando de instalação de novo, com o neuralterm fechado. Se compilou o código, use os arquivos feitos pelo `packaging/package.ps1` |
