# Dependências e ferramentas

[English](DEPENDENCIES.md) · [Voltar ao README](../README.pt-BR.md)

## Como uma dependência chega no computador

1. Cada biblioteca ("crate") está listada com versão exata no `Cargo.toml` da raiz.
2. O `Cargo.lock` guarda também a versão exata e a assinatura de cada biblioteca indireta.
3. Na primeira compilação, o Cargo baixa o código do [crates.io](https://crates.io) pra um cache na
   sua pasta de usuário.
4. Tudo é compilado no seu computador e **juntado num único executável**. Você não instala essas
   bibliotecas separadamente, e elas não deixam serviços rodando.

O programa `neuralterm` é montado com cerca de 110 crates, contando as indiretas e as dele mesmo.

## Dependências diretas

| Crate | Versão | Licença | Quem usa | Papel |
|---|---|---|---|---|
| [alacritty_terminal](https://github.com/alacritty/alacritty) | 0.26.0 | Apache-2.0 | ne-pty, ne-vt | Pseudoterminal, interpretador de sequências, grade |
| [winit](https://github.com/rust-windowing/winit) | 0.30.13 | Apache-2.0 | neuralterm | Janela, teclado, laço de eventos |
| [wgpu](https://github.com/gfx-rs/wgpu) | 30.0.2 | MIT ou Apache-2.0 | ne-render | Acesso à placa de vídeo (DirectX 12 / Vulkan) |
| [swash](https://github.com/dfrg/swash) | 0.2.10 | Apache-2.0 ou MIT | ne-render | Transforma o contorno da fonte em figura |
| [crossbeam-channel](https://github.com/crossbeam-rs/crossbeam) | 0.5.17 | MIT ou Apache-2.0 | ne-vt | Leva avisos de uma thread pra outra |
| [pollster](https://github.com/zesterer/pollster) | 1.0.3 | MIT ou Apache-2.0 | ne-render | Espera duas chamadas de preparo da placa |
| [bytemuck](https://github.com/Lokathor/bytemuck) | 1.25.2 | Zlib, Apache-2.0 ou MIT | ne-render | Converte dados em bytes pra placa com segurança |
| [sysinfo](https://github.com/GuillaumeGomez/sysinfo) | 0.40.5 | MIT | só ne-bench | Lê memória e CPU de um processo |

## Como cada uma se comporta

**alacritty_terminal**
- Cria uma thread "PTY reader" que espera a saída da shell e interpreta.
- No Windows, cria mais uma thread pra ler e uma pra escrever nos canais do ConPTY, e pede pro
  Windows avisar quando a shell fechar.
- Guarda a tela e até 10.000 linhas de histórico na memória.
- No Windows, usa um `conpty.dll` se achar um no caminho de busca de DLLs; se não, usa o
  pseudoconsole do próprio Windows. Não deixe pastas desconhecidas no seu `PATH`.

**winit**
- Roda na thread principal. Com `ControlFlow::Wait`, dorme entre um evento e outro.

**wgpu**
- Só um tipo de acesso gráfico é compilado em cada sistema, pra não carregar código sem uso.
- Rodando, carrega o Direct3D do Windows e o driver da placa de vídeo, que ficam dentro do processo
  do neuralterm e contam na memória dele.
- Quando há mais de uma placa, pede a de baixo consumo.

**swash**
- Roda na CPU, uma vez por letra nova. O resultado fica guardado no atlas.

**crossbeam-channel, pollster, bytemuck**
- Ajudantes pequenos, sem atividade em segundo plano. O `pollster` só age enquanto a janela abre.

**sysinfo**
- Não faz parte do terminal. Só o medidor usa.

## O que o executável pega do sistema

No Windows, o `neuralterm.exe` depende de:

| De onde | Pra quê |
|---|---|
| DLLs básicas do Windows (`kernel32`, `user32`, `gdi32`, `dwmapi`...) | Processo, janela, teclado |
| `dxgi`, `d3d12`, `d3dcompiler_47` e o driver de vídeo | Desenhar |
| `VCRUNTIME140.dll` e a biblioteca C | Exigidas por programas feitos com o compilador da Microsoft. Se faltar, instale o Visual C++ Redistributable |
| `conhost.exe` (aberto pelo Windows) | Mantém o pseudoconsole |
| Uma fonte da pasta `Fonts` do Windows | Texto |
| A sua shell | Executa os comandos |

O neuralterm em si não abre conexão de rede e não instala serviço.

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

Nenhum programa pronto é publicado automaticamente: o GitHub Actions só confere se o código funciona.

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
