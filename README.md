# KeyCast

Mostra as teclas que estás a premir num overlay no ecrã, ao estilo dos visualizadores de teclado usados em tutoriais, screencasts e lives.

- Janela de overlay transparente, sempre por cima, sem decorações, fora da barra de tarefas e click-through: nunca rouba foco nem cliques.
- Bandeja do sistema com pausa, posição, modo, definições, arranque automático e saída.
- Keycaps ao estilo do teclado Mac, com glifos ⌘ ⌥ ⌃ ⇧ e teclas largas proporcionais.
- Modos de teclas individuais, só combinações ou ambos.
- Agrupamento de repetições (`A ×3`), histórico limitado e desaparecimento com fade.
- Tema claro, escuro ou automático, escala, opacidade e margem configuráveis.
- Funciona em macOS, Windows e Linux (X11).

## Stack

Tauri v2 + Rust, React + TypeScript + Vite, TanStack Router, Tailwind CSS e `rdev` para a captura global.

## Requisitos

- Node.js 22 ou superior e pnpm 10.
- Rust estável (`rustup`).
- Dependências do Tauri para o teu sistema: https://v2.tauri.app/start/prerequisites/

No Ubuntu/Debian:

```bash
sudo apt install libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev patchelf libgtk-3-dev libx11-dev
```

## Desenvolvimento

```bash
pnpm install
pnpm tauri dev
```

O frontend sozinho corre com `pnpm dev` em `http://localhost:1420`, mas os comandos e eventos do Tauri só existem dentro da aplicação.

## Build

```bash
pnpm tauri build
```

O workflow em `.github/workflows/build.yml` compila para macOS, Windows e Linux a cada push e pull request.

## Como usar

A aplicação arranca na bandeja. O overlay aparece no canto inferior esquerdo do monitor escolhido.

- **Pausar/retomar:** item da bandeja ou atalho global `Ctrl+Alt+K` (configurável).
- **Posição:** canto inferior esquerdo ou direito.
- **Modo:** teclas individuais, só combinações, ou ambos.
- **Definições:** abre uma janela com todas as opções, persistidas em `settings.json` pelo `tauri-plugin-store`.

O overlay posiciona-se no monitor onde está o cursor, ou no monitor principal, conforme a definição. A margem é aplicada em píxeis lógicos e escala com o HiDPI.

## Permissões e limitações por sistema

### macOS

O `rdev` lê o teclado através de um event tap do sistema. São necessárias duas autorizações em **Privacidade e Segurança**:

1. **Acessibilidade** — para observar eventos de teclado.
2. **Monitorização de Entrada** — para receber eventos de outras aplicações.

Sem elas, a janela de definições mostra um aviso com um botão que abre o painel certo. Depois de autorizar, reinicia o KeyCast. A aplicação usa `ActivationPolicy::Accessory`, por isso não aparece no Dock; vive na bandeja.

O listener corre numa thread própria e não bloqueia a thread principal.

### Linux

A captura global do `rdev` só funciona em **X11**. Em **Wayland**, os eventos de teclado não são expostos às aplicações e o overlay não recebe nada. O KeyCast detecta `XDG_SESSION_TYPE=wayland` e mostra um aviso nas definições.

A transparência do overlay depende de um compositor gráfico em X11; sem compositor, algumas sessões desenham o fundo da janela em vez de o deixar transparente.

Alternativas:

- Iniciar a sessão em X11 ou usar XWayland para a aplicação (a captura global continua limitada ao que o compositor expõe).
- Ler `/dev/input` diretamente com `evdev`, fora do âmbito desta versão, o que exige acesso ao grupo `input`:

```bash
sudo usermod -aG input "$USER"
```

Depois de alterar o grupo, sai e volta a entrar na sessão. O acesso a `/dev/input` dá ao processo leitura de todas as teclas do sistema; avalia o risco antes de o fazeres.

### Windows

Aplicações executadas com privilégios elevados (por exemplo, alguns instaladores ou consolas de administrador) podem não ser capturadas se o KeyCast estiver a correr como utilizador normal. Para as capturar, inicia o KeyCast como administrador.

## Privacidade

O KeyCast **nunca guarda nem envia as teclas premidas**. Os eventos ficam apenas em memória, o suficiente para desenhar o overlay, e são descartados quando expiram. Não há histórico em disco, telemetria, rede ou logs de teclas.

As definições guardadas são apenas preferências visuais e de comportamento (posição, modo, duração, escala, atalho, etc.).

**Campos de password:** não é possível detectar de forma fiável quando o foco está num campo de password. Pausa a captura com o atalho antes de escrever dados sensíveis. O aviso também está nas definições.

## Testes

```bash
cargo test --manifest-path src-tauri/Cargo.toml
```

Os testes cobrem o mapeamento de teclas, a classificação de combinações, o agrupamento de repetições, a expiração do histórico, os filtros de modo e a validação do atalho.

## Estrutura

```text
src-tauri/src/
  main.rs            ponto de entrada
  lib.rs             builder do Tauri, plugins e setup
  keyboard/          listener rdev, mapeamento e histórico
  tray.rs            ícone e menu da bandeja
  windows.rs         overlay e janela de definições
  settings.rs        modelo, limites e persistência
  commands.rs        comandos Tauri e aplicação das definições
  shortcut.rs        atalho global
  permissions.rs     Wayland e permissões do macOS
src/
  routes/            /overlay, /settings e raiz
  components/        Keycap, KeyGroup, KeyOverlay
  hooks/             eventos, definições e tema
  lib/               tipos e strings
  strings/pt-PT.json textos da interface e da bandeja
```

Os textos da interface estão centralizados em `src/strings/pt-PT.json`, usado pelo React e pelo menu nativo em Rust. Para traduzir, copia o ficheiro e ajusta o import em `src/lib/i18n.ts` e o `include_str!` em `src-tauri/src/tray.rs`.

## Contribuir

1. Cria uma branch.
2. Mantém o código e os identificadores em inglês; os textos visíveis ficam no ficheiro de strings em pt-PT.
3. Corre `cargo test --manifest-path src-tauri/Cargo.toml`, `cargo check --manifest-path src-tauri/Cargo.toml` e `pnpm build` antes de abrir o pull request.
4. Abre o pull request com uma descrição do comportamento alterado e como o testaste em cada sistema.
