# Dependências e ferramentas

[English](DEPENDENCIES.md) · [Voltar ao README](../README.pt-BR.md)

## Como uma dependência chega no computador

1. Cada biblioteca ("crate") está listada com versão exata no `Cargo.toml` da raiz.
2. O `Cargo.lock` guarda também a versão exata e a assinatura de cada biblioteca indireta.
3. Na primeira compilação, o Cargo baixa o código do [crates.io](https://crates.io) pra um cache na
   sua pasta de usuário.
4. Tudo é compilado no seu computador e **juntado num único executável**. Você não instala essas
   bibliotecas separadamente, e elas não deixam serviços rodando.

No Windows, o programa `neuralterm` é montado com cerca de 70 crates e o `nfetch` com cerca de 20,
contando as indiretas e as do próprio projeto. A rosquinha não usa biblioteca de fora.

## Dependências diretas

| Crate | Versão | Licença | Quem usa | Papel |
|---|---|---|---|---|
| [alacritty_terminal](https://github.com/alacritty/alacritty) | 0.26.0 | Apache-2.0 | ne-pty, ne-vt | Pseudoterminal, interpretador de sequências, grade |
| [winit](https://github.com/rust-windowing/winit) | 0.30.13 | Apache-2.0 | neuralterm | Janela, teclado, mouse, laço de eventos |
| [softbuffer](https://github.com/rust-windowing/softbuffer) | 0.4.8 | MIT ou Apache-2.0 | neuralterm | Coloca um bloco de pixels na janela |
| [swash](https://github.com/dfrg/swash) | 0.2.10 | Apache-2.0 ou MIT | ne-render | Transforma o contorno da fonte em figura |
| [memmap2](https://github.com/RazrFalcon/memmap2-rs) | 0.9.12 | MIT ou Apache-2.0 | ne-render | Mapeia os arquivos de fonte na memória |
| [arboard](https://github.com/1Password/arboard) | 3.7.0 | MIT ou Apache-2.0 | neuralterm | Área de transferência |
| [windows-sys](https://github.com/microsoft/windows-rs) | 0.61.2 | MIT ou Apache-2.0 | neuralterm, ne-fetch, ne-tools (Windows) | Transparência, ícone, abrir links; dados do sistema; console |
| [crossbeam-channel](https://github.com/crossbeam-rs/crossbeam) | 0.5.17 | MIT ou Apache-2.0 | ne-vt | Leva avisos de uma thread pra outra |
| [sysinfo](https://github.com/GuillaumeGomez/sysinfo) | 0.40.5 | MIT | ne-fetch, ne-bench | Lê dados do sistema e de processos |

## Como cada uma se comporta

**alacritty_terminal**
- Cria uma thread "PTY reader" que espera a saída da shell e interpreta.
- No Windows, cria mais uma thread pra ler e uma pra escrever nos canais do ConPTY, e pede pro
  Windows avisar quando a shell fechar.
- Guarda a tela e até 10.000 linhas de histórico na memória, então a memória cresce conforme o histórico enche.
- No Windows, usa um `conpty.dll` se achar um no caminho de busca de DLLs; se não, usa o
  pseudoconsole do próprio Windows. Não deixe pastas desconhecidas no seu `PATH`.
- A sequência dela que mexe na área de transferência (OSC 52) fica desligada.

**winit**
- Roda na thread principal e dorme entre um evento e outro.

**softbuffer**
- Entrega ao pintor um bloco de memória do tamanho da janela. No Windows, os retângulos que mudaram são
  copiados pra tela pelo GDI; no Linux, pelo X11 ou Wayland. O neuralterm não carrega driver de vídeo
  pra desenhar.

**swash**
- Roda na CPU, uma vez por letra e estilo novos. O resultado fica guardado.

**memmap2**
- Faz o sistema ler só as partes do arquivo de fonte que são usadas. Fontes reserva só são abertas na
  primeira vez que uma letra precisa delas.

**arboard**
- Só age quando você copia ou cola. No Linux com X11, o texto copiado continua disponível enquanto a
  janela que copiou estiver aberta.

**windows-sys**
- Só as declarações das funções do Windows, sem código rodando por conta própria.

**crossbeam-channel**
- Um ajudante pequeno, sem atividade em segundo plano.

**sysinfo**
- Não faz parte do terminal em si. O `nfetch` e o medidor usam, e ela só trabalha enquanto eles rodam.

## O que o executável pega do sistema

Não precisa instalar nada além do Windows: a biblioteca C da Microsoft vai dentro dos executáveis
(`.cargo/config.toml`). No Windows, o `neuralterm.exe` depende de:

| De onde | Pra quê |
|---|---|
| DLLs básicas do Windows (`kernel32`, `user32`, `gdi32`, `dwmapi`, `shell32`...) | Processo, janela, teclado, desenho |
| `conhost.exe` (aberto pelo Windows) | Mantém o pseudoconsole |
| Fontes das pastas de fontes do Windows e do usuário | Texto |
| Registro do Windows, só leitura (`nfetch`) | Placa de vídeo e modelo da máquina |
| A sua shell | Executa os comandos |

O neuralterm em si não abre conexão de rede e não instala serviço. Ctrl+clique num link entrega o
endereço pro seu navegador ou programa de e-mail padrão.
## O ícone

O ícone `$>` é o arquivo `crates/neuralterm/assets/neuralterm.ico`. Um script de compilação curto
(`crates/neuralterm/build.rs`) coloca ele dentro do executável do Windows, sem ferramenta ou biblioteca
extra.

## Ferramentas

| Ferramenta | O que faz aqui |
|---|---|
| `rustup` | Instala e atualiza o Rust |
| `cargo` | Baixa dependências, compila, testa |
| `rustfmt` | Mantém o código formatado igual |
| `clippy` | Aponta prováveis erros |
| Visual Studio Build Tools (Windows) | Montador do executável e bibliotecas do Windows |
| Git | Histórico de versões; `git push` envia pro GitHub |
| GitHub Actions | Repete formato, análise, testes e compilação no Windows e no Linux a cada push |

Programas prontos só são publicados quando uma etiqueta de versão é enviada: o GitHub compila nas
máquinas dele e anexa o zip e o SHA-256 a uma versão (release). O zip leva as licenças de todas as
bibliotecas que estão dentro dele (`LICENSES.txt`).

## Ajustes da versão final

`lto = "fat"`, `codegen-units = 1`, `panic = "abort"` e `strip = true` trocam compilação mais demorada
por um executável menor.

## Atualizar uma dependência

1. Mude a versão no `Cargo.toml` da raiz.
2. Rode `cargo build` e leia o histórico de mudanças da biblioteca se algo quebrar.
3. Rode os comandos de formato, análise e teste do [tutorial](TUTORIAL.pt-BR.md#6-mudar-o-código).
4. Salve o `Cargo.toml` junto com o `Cargo.lock`.

Pra ver a árvore completa:

```sh
cargo tree -p neuralterm
```
