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
Também precisa de um driver Vulkan e uma fonte monoespaçada (DejaVu Sans Mono ou Liberation Mono).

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

![Unicode e bordas](screenshots/unicode.png)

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
    UI --> R[ne-render: atlas e placa de vídeo]
    R --> W[Janela]
```

1. A janela recebe a tecla. O arquivo `neuralterm/src/keys.rs` transforma em bytes: Enter vira
   `\r`, Ctrl+C vira o byte 3, seta pra cima vira `ESC [ A`.
2. Os bytes entram no **pseudoterminal**: ConPTY no Windows, `openpty` no Linux. Pra shell, parece
   um terminal de verdade.
3. O terminal não desenha o que você digitou. Quem devolve é a shell (o "eco").
4. Uma **thread de IO** separada lê a saída da shell e entrega ao interpretador, que entende as
   sequências de controle e atualiza uma grade de células.
5. A thread de IO acorda a janela. Uma enxurrada de texto deixa só um redesenho na fila.
6. A thread da janela copia a parte visível da grade e o desenhista pinta.

### Desenhar texto

A placa de vídeo não sabe desenhar letras sozinha. Na primeira vez que uma letra aparece, o `swash`
transforma o contorno dela numa figurinha em tons de cinza. A figurinha fica guardada numa textura
de 1024 x 1024, o **atlas de glifos**. Depois disso, desenhar a letra é só copiar um retângulo do atlas.

A fonte usada é a primeira encontrada: Cascadia Mono, Consolas ou Courier New no Windows; DejaVu
Sans Mono ou Liberation Mono no Linux.

### Não fazer nada, gastando pouco

O laço de eventos usa `ControlFlow::Wait`: o programa dorme até o sistema entregar um evento. Não
há relógio redesenhando a janela nem laço próprio de verificação.

### Abrir e fechar

- A janela fica escondida até o primeiro quadro ficar pronto, pra não piscar branco.
- No Windows, o ConPTY pergunta onde está o cursor e espera a resposta antes de continuar. Quem
  responde é o `ne-vt`.
- Quando a shell termina, a janela fecha.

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

O `ne-bench` abre o neuralterm, espera 5 segundos, mede por 60 segundos, fecha e mostra uma tabela.
Não mexa na janela enquanto ele roda. Opções: `--seconds 30`, `--settle 10`.

"Working set" conta toda a memória do programa que está na RAM, inclusive partes divididas com outros
programas. A coluna "Memória" do Gerenciador de Tarefas mostra só a parte exclusiva, por isso é menor.
A shell é um processo separado e não entra na conta.

## 8. Se der problema

| Problema | O que ver |
|---|---|
| `linker 'link.exe' not found` | Instale o Visual Studio Build Tools (passo 2) |
| `cargo` não é reconhecido | Feche e abra o terminal depois de instalar o Rust |
| A janela não aparece | Rode sem `--release` (`cargo run -p neuralterm`) pra ver a mensagem de erro; atualize o driver de vídeo |
| `no monospaced system font found` | Instale uma das fontes citadas em "Desenhar texto" |
| Uma letra aparece como quadrado | A fonte não tem essa letra |
