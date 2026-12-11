use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use modelos::{App, Modo, PALETA, Painel};
use std::io;

mod modelos;
mod ui;

fn main() -> io::Result<()> {
    let mut app = App::novo();
    let mut terminal = ratatui::init();

    let resultado = executar_loop(&mut terminal, &mut app);

    ratatui::restore();
    resultado
}

fn executar_loop(terminal: &mut ratatui::DefaultTerminal, app: &mut App) -> io::Result<()> {
    loop {
        terminal.draw(|frame| ui::desenhar(frame, app))?;

        if let Event::Key(tecla) = event::read()? {
            if tecla.kind != KeyEventKind::Press {
                continue;
            }

            match app.modo {
                Modo::Normal => match tecla.code {
                    KeyCode::Char('q') => break,
                    KeyCode::Left | KeyCode::Char('h') => app.painel_ativo = Painel::Projetos,
                    KeyCode::Right | KeyCode::Char('l') => {
                        if !app.projetos.is_empty() {
                            app.painel_ativo = Painel::Tarefas;
                        }
                    }
                    KeyCode::Up | KeyCode::Char('k') => app.mover_cima(),
                    KeyCode::Down | KeyCode::Char('j') => app.mover_baixo(),
                    KeyCode::Tab => app.indentar(1),
                    KeyCode::BackTab => app.indentar(-1),
                    KeyCode::Char(' ') | KeyCode::Enter => app.alternar_concluida(),
                    KeyCode::Char('r') => app.recarregar(),
                    KeyCode::Char('b') => app.criar_backup(),
                    KeyCode::Char('a') => {
                        app.buffer_texto.clear();
                        app.cursor_pos = 0;
                        if app.projetos.is_empty() || app.painel_ativo == Painel::Projetos {
                            app.modo = Modo::NovoProjeto;
                        } else {
                            app.modo = Modo::NovaTarefa;
                        }
                    }
                    KeyCode::Char('e') => match app.painel_ativo {
                        Painel::Projetos => {
                            if let Some(p) = app.projetos.get(app.projeto_selecionado) {
                                app.buffer_texto = p.nome.clone();
                                app.cursor_pos = app.buffer_texto.chars().count();
                                app.modo = Modo::EditarItem;
                            }
                        }
                        Painel::Tarefas => {
                            if let Some(p) = app.projetos.get(app.projeto_selecionado) {
                                if let Some(t) = p.tarefas.get(app.tarefa_selecionada) {
                                    app.buffer_texto = t.texto.clone();
                                    app.cursor_pos = app.buffer_texto.chars().count();
                                    app.modo = Modo::EditarItem;
                                }
                            }
                        }
                    },
                    KeyCode::Char('d') => app.deletar_selecionado(),
                    KeyCode::Char('1') => {
                        app.tema.fundo_idx = (app.tema.fundo_idx + 1) % PALETA.len();
                        app.salvar_tema();
                    }
                    KeyCode::Char('2') => {
                        app.tema.texto_idx = (app.tema.texto_idx + 1) % PALETA.len();
                        app.salvar_tema();
                    }
                    KeyCode::Char('3') => {
                        app.tema.destaque_idx = (app.tema.destaque_idx + 1) % PALETA.len();
                        app.salvar_tema();
                    }
                    _ => {}
                },
                Modo::NovoProjeto | Modo::NovaTarefa | Modo::EditarItem => match tecla.code {
                    KeyCode::Esc => {
                        app.buffer_texto.clear();
                        app.cursor_pos = 0;
                        app.modo = Modo::Normal;
                    }
                    KeyCode::Enter => app.confirmar_texto(),
                    KeyCode::Left => app.mover_cursor_esquerda(),
                    KeyCode::Right => app.mover_cursor_direita(),
                    KeyCode::Home => app.mover_cursor_inicio(),
                    KeyCode::End => app.mover_cursor_fim(),
                    KeyCode::Backspace => app.apagar_antes_cursor(),
                    KeyCode::Delete => app.apagar_no_cursor(),
                    KeyCode::Char(c) => app.inserir_char(c),
                    _ => {}
                },
                Modo::Popup => match tecla.code {
                    KeyCode::Enter | KeyCode::Esc | KeyCode::Char(' ') => {
                        app.mensagem_popup = None;
                        app.modo = Modo::Normal;
                    }
                    _ => {}
                },
            }
        }
    }
    Ok(())
}
