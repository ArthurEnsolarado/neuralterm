# neuralterm

é só um terminal com um monte de coisa pra trabalhar, mas é legal. e rápido.

[English](README.md) · [Tutorial](docs/TUTORIAL.pt-BR.md) · [Dependências](docs/DEPENDENCIES.pt-BR.md)

![Digitando um comando no neuralterm](docs/screenshots/typing.png)

neuralterm é um emulador de terminal nativo, escrito em Rust. Ele roda a sua própria shell dentro
de um pseudoterminal e desenha o texto com a placa de vídeo. Sem web view, sem Electron e sem
linguagem de shell nova.

> Versão inicial: dá pra abrir uma shell e digitar nela. Ainda não serve como terminal do dia a dia.

## O que ele faz

- **A sua shell**: no Windows, PowerShell 7, depois Windows PowerShell, depois `cmd`. No Linux, `$SHELL`.
- **Qualquer programa**: `neuralterm -e <programa> [argumentos...]`.
- **Texto pela placa de vídeo**: DirectX 12 no Windows, Vulkan no Linux, com atlas de letras.
- **Motor de terminal testado**: sequências de controle, estado da tela e reajuste das linhas pelo
  [`alacritty_terminal`](https://crates.io/crates/alacritty_terminal).
- **Teclado**: texto, setas, Home/End, Page Up/Down, F1 a F12, combinações com Ctrl e Alt.
- **Quieto quando parado**: dorme até chegar uma tecla, saída da shell ou evento da janela.
- **Medidor incluído**: `ne-bench` mostra memória parada, CPU e tamanho do programa.

## O que ele não faz

- O texto é desenhado em uma cor só.
- Não dá pra rolar o histórico.
- Não tem seleção, copiar, colar nem mouse.
- Não tem fonte reserva: letra que falta na fonte do sistema aparece como um quadrado.
- Não tem arquivo de configuração. O título da janela é fixo.
- Desenvolvido e testado no Windows 11. No Linux ele é compilado pelo CI, mas não foi testado numa área de trabalho.

## Compilar e rodar

Você precisa do [Rust](https://rustup.rs) (1.95 ou mais novo). No Windows, precisa também do
Visual Studio Build Tools com o pacote "Desenvolvimento para desktop com C++".

```sh
git clone https://github.com/ArthurEnsolarado/neuralterm.git
cd neuralterm
cargo run --release -p neuralterm
```

O [tutorial](docs/TUTORIAL.pt-BR.md) explica a instalação, o uso e como funciona por dentro.

## Prints

| Digitando um comando | Unicode e bordas |
|---|---|
| ![Digitando](docs/screenshots/typing.png) | ![Unicode](docs/screenshots/unicode.png) |

## Organização

| Parte (crate) | Papel |
|---|---|
| `neuralterm` | O programa: janela, teclado, linha de comando |
| `ne-vt` | Motor do terminal, atrás do trait `VtEngine` |
| `ne-pty` | Abre a shell dentro de um pseudoterminal |
| `ne-render` | Desenha a grade de letras na placa de vídeo |
| `ne-bench` | Mede um neuralterm rodando |
