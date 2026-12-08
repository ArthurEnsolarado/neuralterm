# Tutorial do neuralterm

[English](TUTORIAL.md) · [Voltar ao README](../README.pt-BR.md)

## 1. Terminal não é shell

São dois programas diferentes:

- A **shell** (PowerShell, `cmd`, bash...) lê os comandos e executa.
- O **terminal** é a janela. Ele manda suas teclas pra shell e desenha o que a shell responde.

O neuralterm é só o terminal.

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
cargo run --release -p neuralterm
```

A primeira compilação baixa e compila todas as dependências, por isso demora vários minutos.
As próximas compilam só o que mudou.

O programa pronto fica em `target/release/neuralterm` (`neuralterm.exe` no Windows).

## 4. Usar

Digite comandos como em qualquer terminal. Fechar a janela encerra a shell, e `exit` fecha a janela.

A janela não tem barra de título. As três bolinhas no canto de cima minimizam, maximizam e fecham.

| Para | Faça isto |
|---|---|
| Mover a janela | Arraste a faixa vazia do topo, ou Alt+arraste em qualquer lugar |
| Maximizar / voltar | Dois cliques na faixa do topo, a bolinha do meio, ou Ctrl+Shift+Enter |
| Redimensionar | Arraste qualquer borda ou canto |
| Minimizar / fechar | Ctrl+Shift+M / Ctrl+Shift+W |
| Janela nova | Ctrl+Shift+N |
| Copiar / colar | Ctrl+Shift+C / Ctrl+Shift+V (ou Shift+Insert) |
| Rolar o histórico | Roda do mouse, Shift+PageUp/PageDown/Home/End |
| Selecionar trecho / palavra / linha | Arraste / dois cliques / três cliques |
| Abrir um link | Ctrl+clique |

Ctrl+C sozinho continua interrompendo o programa. Digitar volta pro fim do histórico.

Quando um programa pede o mouse (um editor ou gerenciador de arquivos, por exemplo), os cliques vão
pra ele. Segure Shift pra selecionar texto.

![Histórico e seleção](screenshots/history.png)

Pra rodar um programa específico no lugar da shell:

```sh
cargo run --release -p neuralterm -- -e cmd.exe
```

Programas abertos dentro do neuralterm reconhecem ele por estas variáveis:

| Variável | Valor |
|---|---|
| `TERM_PROGRAM` | `neuralterm` |
| `NEURALTERM` | `1` |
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
repinta poucas células, não a janela.

Bordas (`─ │ ╭ ╬`), blocos (`█ ▒ ▌`) e setas de prompt são desenhados pelo próprio programa em vez de
vir da fonte, então os vizinhos sempre se encostam.

Não precisa de placa de vídeo: tudo é pintado pela CPU.

### Não fazer nada, gastando pouco

O laço de eventos dorme até o sistema entregar um evento. Os únicos relógios são curtos e servem pra
encerrar um efeito: o piscar da borda no "bell" e a marca de posição da rolagem.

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

## 7. Medir

```sh
cargo build --release
```

```sh
cargo run --release -p ne-bench
```

O `ne-bench` mostra duas tabelas. A primeira abre o neuralterm algumas vezes e mede memória e CPU
parado, memória com o histórico cheio e o tempo pra imprimir um arquivo grande. A segunda cronometra só
o pintor, sem janela. Não mexa nas janelas enquanto ele roda. Opções: `--seconds 30`, `--settle 10`.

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
| Copiar não faz nada | Selecione o texto antes, depois aperte Ctrl+Shift+C |
