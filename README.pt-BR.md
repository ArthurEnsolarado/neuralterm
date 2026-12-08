# neuralterm

é só um terminal com um monte de coisa pra trabalhar, mas é legal. e rápido.

[English](README.md) · [Tutorial](docs/TUTORIAL.pt-BR.md) · [Dependências](docs/DEPENDENCIES.pt-BR.md)

![Cores, estilos de texto e bordas no neuralterm](docs/screenshots/colors.png)

neuralterm é um emulador de terminal nativo, escrito em Rust. Ele roda a sua própria shell dentro de
um pseudoterminal e desenha o texto ele mesmo, pela CPU, repintando só o que mudou. Sem web view,
sem Electron e sem linguagem de shell nova.

> Versão inicial. Desenvolvido e testado no Windows 11.

## O que ele faz

**Terminal**

- A sua shell: no Windows, PowerShell 7, depois Windows PowerShell, depois `cmd`. No Linux, `$SHELL`.
- Qualquer programa: `neuralterm -e <programa> [argumentos...]`.
- Cores de 16, 256 e 24 bits; negrito, itálico, sublinhado, riscado, apagado e invertido.
- 10.000 linhas de histórico, linhas que se reajustam ao redimensionar, programas de tela cheia.
- Seleção por letra, palavra ou linha; copiar e colar, com "bracketed paste".
- Mouse nos programas que pedem. Segure Shift pra selecionar.
- Links clicáveis (Ctrl+clique), título da janela definido pelos programas.
- Programas não conseguem ler nem mudar sua área de transferência sozinhos.

**Janela**

- Janela escura sem borda, levemente transparente e de cantos arredondados no Windows.
- Três botões em bolinha que acendem quando o mouse passa.
- Bordas, blocos e setas de prompt são desenhados pelo próprio programa, então se encaixam sem falhas.
- Fontes reserva pra símbolos e escritas asiáticas.

**Leve**

- Dorme até chegar uma tecla, saída da shell ou evento da janela.
- Medidor incluído: `ne-bench`.

## Como usar

| Para | Faça isto |
|---|---|
| Mover a janela | Arraste a faixa vazia do topo, ou Alt+arraste em qualquer lugar |
| Maximizar / voltar | Dois cliques na faixa do topo, a bolinha do meio, ou Ctrl+Shift+Enter |
| Redimensionar | Arraste qualquer borda ou canto |
| Minimizar | Bolinha da esquerda, ou Ctrl+Shift+M |
| Fechar | Bolinha da direita, Ctrl+Shift+W, ou `exit` |
| Janela nova | Ctrl+Shift+N |
| Copiar / colar | Ctrl+Shift+C / Ctrl+Shift+V (ou Shift+Insert) |
| Rolar o histórico | Roda do mouse, Shift+PageUp/PageDown/Home/End |
| Selecionar palavra / linha | Dois / três cliques |
| Abrir um link | Ctrl+clique |

## O que ele não faz

- Não tem arquivo de configuração: cores, fonte, tamanho e atalhos são fixos.
- Não busca no histórico.
- Não tem ligaduras. Acentos guardados como letra separada (combinante) não são desenhados.
- Emojis são desenhados em uma cor só.
- Sublinhado ondulado, duplo ou pontilhado aparece como sublinhado comum. O cursor é sempre um bloco.
- Transparência só no Windows.
- No Linux ele é compilado e testado pelo CI, mas não foi testado numa área de trabalho.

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

| Digitando comandos | Histórico e seleção |
|---|---|
| ![Digitando](docs/screenshots/typing.png) | ![Histórico](docs/screenshots/history.png) |

## Organização

| Parte (crate) | Papel |
|---|---|
| `neuralterm` | O programa: janela, teclado, mouse, área de transferência |
| `ne-vt` | Motor do terminal, atrás do trait `VtEngine` |
| `ne-pty` | Abre a shell dentro de um pseudoterminal |
| `ne-render` | Pinta a grade de letras num bloco de pixels |
| `ne-bench` | Mede memória, CPU e tempo de desenho |
