# neuralterm

é só um terminal com um monte de coisa pra trabalhar, mas é legal. e rápido.

[English](README.md) · [Tutorial](docs/TUTORIAL.pt-BR.md) · [Dependências](docs/DEPENDENCIES.pt-BR.md)

![neuralterm abrindo com o nfetch e a rosquinha girando](docs/screenshots/fetch.png)

neuralterm é um emulador de terminal nativo, escrito em Rust. Ele roda a sua própria shell dentro de
um pseudoterminal e desenha o texto ele mesmo, pela CPU, repintando só o que mudou. Sem web view,
sem Electron e sem linguagem de shell nova.

> Versão inicial. Desenvolvido e testado no Windows 11.

## Instalar

Windows 10 (1809) ou mais novo, 64 bits. Cole no PowerShell:

```powershell
irm https://raw.githubusercontent.com/ArthurEnsolarado/neuralterm/main/install.ps1 | iex
```

Ele baixa a última [versão](https://github.com/ArthurEnsolarado/neuralterm/releases/latest), confere o
arquivo e coloca o neuralterm no Menu Iniciar. Não pede administrador e não precisa instalar mais nada.
Rode de novo pra atualizar (com o neuralterm fechado). Pra remover, use "Aplicativos instalados" nas
Configurações do Windows.

Também dá pra baixar o zip na página de versões e abrir o `neuralterm.exe` de qualquer pasta. Os
programas não têm assinatura digital, então o Windows pode avisar sobre um zip baixado pelo navegador.

## O que ele faz

**Terminal**

- A sua shell: no Windows, PowerShell 7, depois Windows PowerShell, depois `cmd`. No Linux, `$SHELL`.
- Qualquer programa: `neuralterm -e <programa> [argumentos...]`.
- Cores de 16, 256 e 24 bits; negrito, itálico, sublinhado, riscado, apagado e invertido.
- 10.000 linhas de histórico, linhas que se reajustam ao redimensionar, programas de tela cheia.
- Seleção por letra, palavra ou linha; arrastar além do topo ou do fim rola e continua selecionando.
- Ctrl+C copia a seleção, ou interrompe quando não há nada selecionado; Ctrl+V e botão direito colam.
- Zoom com Ctrl+roda do mouse.
- Mouse nos programas que pedem. Segure Shift pra selecionar.
- Links clicáveis (Ctrl+clique), título da janela definido pelos programas.
- Programas não conseguem ler nem mudar sua área de transferência sozinhos.

**Janela**

- Janela escura sem borda, levemente transparente e de cantos arredondados no Windows.
- Botões de minimizar, maximizar e fechar, e ícone próprio `$>` no Windows.
- Bordas, blocos e setas de prompt são desenhados pelo próprio programa, então se encaixam sem falhas.
- Fontes reserva pra símbolos e escritas asiáticas.

**Extras**

- `nfetch`: um resumo da sua máquina ao lado do logo, mostrado quando o terminal abre.
- Uma rosquinha 3D girando no canto, a famosa `donut.c`. Ctrl+Shift+D desliga, e o comando `donut`
  mostra uma grande.
- No PowerShell, o Tab abre um menu com todas as opções pra completar.
- [Comandos](#comandos) próprios. O `nhelp` lista todos.

**Leve**

- Dorme até chegar uma tecla, saída da shell ou evento da janela.
- Medidor incluído: `ne-bench`.

## Como usar

| Para | Faça isto |
|---|---|
| Mover a janela | Arraste a faixa vazia do topo, ou Alt+arraste em qualquer lugar |
| Maximizar / voltar | Dois cliques na faixa do topo, o botão quadrado, ou Ctrl+Shift+Enter |
| Redimensionar | Arraste qualquer borda ou canto |
| Minimizar | O botão do traço, ou Ctrl+Shift+M |
| Fechar | O botão do X, Ctrl+Shift+W, ou `exit` |
| Janela nova | Ctrl+Shift+N |
| Copiar | Selecione e use Ctrl+C, Ctrl+Shift+C ou o botão direito |
| Colar | Ctrl+V, Ctrl+Shift+V, Shift+Insert ou botão direito |
| Aumentar / diminuir a letra | Ctrl+roda do mouse, ou Ctrl+= e Ctrl+- (Ctrl+0 volta ao normal) |
| Mostrar / esconder a rosquinha | Ctrl+Shift+D |
| Rolar o histórico | Roda do mouse, Shift+PageUp/PageDown/Home/End |
| Selecionar palavra / linha | Dois / três cliques |
| Abrir um link | Ctrl+clique |

## Comandos

O neuralterm acrescenta estes à sua shell:

| Digite | O que acontece |
|---|---|
| `nhelp` | Lista os comandos e atalhos |
| `nfetch` ou `ne-fetch` | Mostra de novo o resumo da sua máquina |
| `donut` ou `ne-donut` | A rosquinha ocupando a janela. Qualquer tecla sai |
| `ne-render` | Mostra cores, estilos de texto, bordas e símbolos |
| `ne-vt` | Mostra o que o motor do terminal faz, e o tamanho da janela |
| `ne-pty` | Mostra como a janela se liga à sua shell |
| `ne-bench` ou `nbench` | Mede memória, CPU e tempo de desenho. Demora alguns minutos e abre janelas |
| `neuralterm` | Abre outra janela |

Todo o resto que você digita é respondido pela shell (`dir`, `cd`, `git`...).

## O que ele não faz

- Não tem arquivo de configuração: cores, fonte, tamanho inicial e atalhos são fixos.
- É um terminal, não uma shell: quem executa os comandos é o PowerShell, `cmd`, bash ou o que você usar.
- Sugestões de comando em cinza enquanto digita vêm da shell (o PowerShell 7 tem).
- Não busca no histórico.
- No Windows, depois de redimensionar, algumas linhas podem aparecer repetidas no histórico.
- Não tem ligaduras. Acentos guardados como letra separada (combinante) não são desenhados.
- Emojis são desenhados em uma cor só.
- Sublinhado ondulado, duplo ou pontilhado aparece como sublinhado comum. O cursor é sempre um bloco.
- Transparência só no Windows.
- No Linux ele é compilado e testado pelo CI, mas não foi testado numa área de trabalho.

## Compilar o código

Você precisa do [Rust](https://rustup.rs) (1.95 ou mais novo). No Windows, precisa também do
Visual Studio Build Tools com o pacote "Desenvolvimento para desktop com C++".

```sh
git clone https://github.com/ArthurEnsolarado/neuralterm.git
cd neuralterm
cargo build --release
```

Depois rode `target/release/neuralterm` (`neuralterm.exe` no Windows). O
[tutorial](docs/TUTORIAL.pt-BR.md#3-baixar-o-código-e-rodar) mostra como colocar no Menu Iniciar.

O [tutorial](docs/TUTORIAL.pt-BR.md) explica a instalação, o uso e como funciona por dentro.

## Prints

| Completando com Tab | Histórico e seleção |
|---|---|
| ![Menu do Tab](docs/screenshots/typing.png) | ![Histórico](docs/screenshots/history.png) |

![Cores, estilos de texto e bordas](docs/screenshots/colors.png)

## Por dentro do código

Para quem vai mexer no neuralterm. São as pastas de código dentro de `crates/`. Vários
[comandos](#comandos) têm o nome delas.

| Parte | Papel |
|---|---|
| `neuralterm` | O programa: janela, teclado, mouse, área de transferência |
| `ne-vt` | Motor do terminal, atrás do trait `VtEngine` |
| `ne-pty` | Abre a shell dentro de um pseudoterminal |
| `ne-render` | Pinta a grade de letras num bloco de pixels |
| `ne-fetch` | O programa `nfetch` |
| `ne-donut` | A rosquinha girando |
| `ne-tools` | Os comandos `nhelp`, `donut`, `ne-render`, `ne-vt` e `ne-pty` |
| `ne-bench` | Mede memória, CPU e tempo de desenho |
