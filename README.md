# tustdo

<img src="assets/tustdo.png" alt="Ícone do tustdo" width="96" align="right" />

Gerenciador de tarefas e projetos no terminal (TUI) escrito em **Rust**, inspirado no [dooit](https://github.com/dooit-org/dooit).

> **tustdo** = **T**arefas + R**ust** + **Do** (*fazer*, em inglês)

---

## Recursos

- **Interface em dois painéis:** lista de projetos à esquerda e tarefas do arquivo `.md` selecionado à direita.
- **Arquivos Markdown reais:** cada projeto é salvo como um arquivo `.md` comum em `~/.config/tustdo/`, compatível com editores externos como Neovim, Obsidian e Kate.
- **Subitens com tabulação:** suporte a até 4 níveis de indentação usando `Tab` e `Shift+Tab`.
- **Edição de texto com cursor UTF-8:** navegação por caractere (`←`/`→`, `Home`/`End`, `Backspace` e `Delete`) com suporte seguro a acentuação.
- **Customização de cores ao vivo:** paleta com 10 cores configuráveis para fundo, texto e destaque, salvas automaticamente em `~/.config/tustdo/tema.json`.
- **Recarga rápida:** sincronize alterações feitas nos arquivos `.md` fora do programa pressionando `r`.
- **Backup em um atalho:** gere um arquivo `.tar.gz` datado com todos os projetos e o tema diretamente na sua pasta pessoal (`~/`).
- **Integração com ambientes desktop:** instalador que registra ícone e lançador `.desktop` (compatível com KDE Plasma, GNOME, XFCE, Cinnamon, MATE e lançadores XDG), abrindo o programa direto no terminal padrão do sistema.

---

## Armazenamento

Por padrão, o **tustdo** utiliza o diretório `$XDG_CONFIG_HOME/tustdo` (ou `~/.config/tustdo` caso a variável não esteja definida):

```text
~/.config/tustdo/
├── tema.json
├── Lista de Supermercado.md
└── Estudos Rust.md
```

Cada lista segue a sintaxe padrão de *task list* em Markdown:

```markdown
- [ ] 1. Refrigerantes
    - [ ] Coca-Cola
    - [x] Pepsi Twist Zero
- [ ] 2. Produtos de limpeza
    - [ ] Cloro
    - [ ] Detergente
```

---

## Instalação e Desinstalação

### Pré-requisitos
- [Rust e Cargo](https://www.rust-lang.org/pt-BR/tools/install) instalados.

### Instalação completa (Terminal + Menu de Aplicativos e Ícone)

O script `install.sh` compila o binário em `~/.cargo/bin/tustdo`, instala o ícone em `hicolor` e cria o atalho `.desktop` com `Terminal=true` para qualquer ambiente desktop Linux:

```bash
git clone [https://github.com/jBenini/tustdo.git](https://github.com/jBenini/tustdo.git)
cd tustdo
chmod +x install.sh
./install.sh
```

Após instalar, você pode executar `tustdo` no terminal ou abrir pelo menu de aplicativos / KRunner digitando **`tustdo`**.

### Apenas via Cargo (somente CLI)

```bash
cargo install --path .
tustdo
```

*(Certifique-se de que `~/.cargo/bin` está no seu `PATH`.)*

### Desinstalação

Para remover o binário, o atalho do menu e o ícone do sistema (mantendo intactos seus projetos em `~/.config/tustdo/`):

```bash
chmod +x uninstall.sh
./uninstall.sh
```

*(Caso queira apagar também suas listas e configurações pessoais, remova manualmente a pasta `~/.config/tustdo/`.)*

---

## Atalhos de Teclado

### Modo Normal

| Tecla | Ação |
| :--- | :--- |
| `←` / `h` | Ir para o painel de **Projetos** |
| `→` / `l` | Ir para o painel de **Atividades** |
| `↑` / `k` e `↓` / `j` | Mover seleção para cima / baixo |
| `Tab` | Aumentar nível de indentação (criar subitem) |
| `Shift + Tab` | Diminuir nível de indentação |
| `Espaço` / `Enter` | Marcar/desmarcar tarefa (ou abrir projeto selecionado) |
| `a` | Adicionar novo projeto ou nova atividade |
| `e` | Editar nome do projeto (renomeia o `.md`) ou texto da atividade |
| `d` | Remover projeto (apaga o `.md`) ou atividade selecionada |
| `r` | Recarregar arquivos `.md` do disco |
| `b` | Gerar backup `.tar.gz` em `~/` |
| `1` / `2` / `3` | Alternar cor de **Fundo** / **Texto** / **Destaque** |
| `q` | Sair |

### Modo de Edição (`a` / `e`)

| Tecla | Ação |
| :--- | :--- |
| `←` / `→` | Mover cursor entre caracteres |
| `Home` / `End` | Ir para o início / fim do texto |
| `Backspace` | Apagar caractere antes do cursor |
| `Delete` | Apagar caractere sob o cursor |
| `Enter` | Confirmar e salvar |
| `Esc` | Cancelar edição |

---

## Backup

Pressionar **`b`** compacta todos os arquivos `.md` e o `tema.json` de `~/.config/tustdo/` diretamente na sua pasta pessoal:

```text
~/backup-projetos-DD-MM-AAAA.tar.gz
```

Uma janela de confirmação exibe o nome do arquivo gerado e a quantidade de projetos incluídos (pressione `Enter`, `Esc` ou `Espaço` para fechar).

---

## Estrutura do Projeto

```text
tustdo/
├── Cargo.toml
├── LICENSE
├── README.md
├── install.sh
├── uninstall.sh
├── assets/
│   └── tustdo.png   # Ícone do aplicativo (512x512)
└── src/
    ├── main.rs      # Loop principal, leitura de eventos e ciclo de vida do terminal
    ├── modelos.rs   # Estado da aplicação, parser Markdown, cursor UTF-8 e backup
    └── ui.rs        # Renderização dos painéis, temas e popup de confirmação
```

### Principais Crates Utilizadas

- [`ratatui`](https://crates.io/crates/ratatui) — interface de terminal (TUI)
- [`crossterm`](https://crates.io/crates/crossterm) — manipulação de terminal e entrada de teclado
- [`serde`](https://crates.io/crates/serde) & [`serde_json`](https://crates.io/crates/serde_json) — persistência do tema
- [`tar`](https://crates.io/crates/tar) & [`flate2`](https://crates.io/crates/flate2) — geração de backups `.tar.gz`
- [`chrono`](https://crates.io/crates/chrono) — formatação de data local nos arquivos de backup

---

## Nota de Estudos

> [!NOTE] Contexto e Autoria
> O **tustdo** foi desenvolvido como um projeto prático durante meus estudos da linguagem **Rust**, com foco em criar uma ferramenta real de uso diário no terminal. O código-fonte, os ajustes de arquitetura e esta documentação foram construídos de forma iterativa em colaboração com o modelo de linguagem **Gemini** (Google, 2026), explorando conceitos como interfaces TUI (`ratatui`/`crossterm`), manipulação de arquivos Markdown, edição segura em UTF-8 e compactação de backups.

---

## Licença

Este projeto é software livre e está distribuído sob os termos da licença **MIT**. Veja o arquivo [LICENSE](LICENSE) para mais detalhes.
