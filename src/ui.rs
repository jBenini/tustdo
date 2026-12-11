use crate::modelos::{App, Modo, Painel};
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap},
};

fn linha_input_com_cursor<'a>(
    texto: &'a str,
    cursor_pos: usize,
    cor_texto: Color,
    cor_destaque: Color,
    cor_fundo: Color,
) -> Line<'a> {
    let chars: Vec<char> = texto.chars().collect();
    let pos = cursor_pos.min(chars.len());

    let antes: String = chars[..pos].iter().collect();
    let sob_cursor: String = if pos < chars.len() {
        chars[pos].to_string()
    } else {
        String::from(" ")
    };
    let depois: String = if pos + 1 < chars.len() {
        chars[pos + 1..].iter().collect()
    } else {
        String::new()
    };

    Line::from(vec![
        Span::styled("> ", Style::default().fg(cor_destaque)),
        Span::styled(antes, Style::default().fg(cor_texto)),
        Span::styled(
            sob_cursor,
            Style::default()
                .bg(cor_destaque)
                .fg(cor_fundo)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(depois, Style::default().fg(cor_texto)),
    ])
}

fn area_centralizada(percent_x: u16, percent_y: u16, area: Rect) -> Rect {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(area);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(vertical[1])[1]
}

pub fn desenhar(frame: &mut Frame, app: &App) {
    let cor_fundo = app.tema.cor_fundo();
    let cor_texto = app.tema.cor_texto();
    let cor_destaque = app.tema.cor_destaque();

    let fundo_geral = Block::default().style(Style::default().bg(cor_fundo).fg(cor_texto));
    frame.render_widget(fundo_geral, frame.area());

    let layout_vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(3), Constraint::Length(3)])
        .split(frame.area());

    let paineis = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(30), Constraint::Percentage(70)])
        .split(layout_vertical[0]);

    // Painel esquerdo: lista projetos, que são arquivos em .md

    let borda_proj = if app.painel_ativo == Painel::Projetos {
        Style::default()
            .fg(cor_destaque)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(cor_texto)
    };

    let bloco_projetos = Block::default()
        .title(" Projetos ")
        .borders(Borders::ALL)
        .border_style(borda_proj)
        .style(Style::default().bg(cor_fundo).fg(cor_texto));

    if app.projetos.is_empty() {
        let aviso = Paragraph::new(
            " Nenhum .md em ~/.config/tustdo\n Pressione 'a' para criar um projeto.",
        )
        .style(Style::default().fg(cor_texto).add_modifier(Modifier::DIM))
        .block(bloco_projetos);
        frame.render_widget(aviso, paineis[0]);
    } else {
        let itens_projetos: Vec<ListItem> = app
            .projetos
            .iter()
            .map(|p| ListItem::new(format!(" {}", p.nome)))
            .collect();

        let lista_projetos = List::new(itens_projetos)
            .block(bloco_projetos)
            .highlight_style(
                Style::default()
                    .fg(cor_destaque)
                    .add_modifier(Modifier::BOLD),
            )
            .highlight_symbol("-> ");

        let mut estado_projetos = ListState::default().with_selected(Some(app.projeto_selecionado));
        frame.render_stateful_widget(lista_projetos, paineis[0], &mut estado_projetos);
    }

    // Painel direito: exibe conteúdos dos arquivo .md selecionado no painel da esquerda

    let borda_tarefas = if app.painel_ativo == Painel::Tarefas {
        Style::default()
            .fg(cor_destaque)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(cor_texto)
    };

    if let Some(proj) = app.projetos.get(app.projeto_selecionado) {
        let bloco_tarefas = Block::default()
            .title(format!(" {}.md ", proj.nome))
            .borders(Borders::ALL)
            .border_style(borda_tarefas)
            .style(Style::default().bg(cor_fundo).fg(cor_texto));

        if proj.tarefas.is_empty() {
            let aviso = Paragraph::new(
                " Arquivo vazio.\n Pressione 'a' para adicionar uma atividade (Tab indenta).",
            )
            .style(Style::default().fg(cor_texto).add_modifier(Modifier::DIM))
            .block(bloco_tarefas);
            frame.render_widget(aviso, paineis[1]);
        } else {
            let itens: Vec<ListItem> = proj
                .tarefas
                .iter()
                .map(|t| {
                    let recuo = "    ".repeat(t.nivel);
                    let traco = if t.nivel > 0 { "- " } else { "" };
                    let check = if t.concluida { "[x]" } else { "[ ]" };
                    let texto = format!("{recuo}{traco}{check} {}", t.texto);

                    let estilo = if t.concluida {
                        Style::default()
                            .fg(cor_texto)
                            .add_modifier(Modifier::CROSSED_OUT | Modifier::DIM)
                    } else {
                        Style::default().fg(cor_texto)
                    };

                    ListItem::new(Line::from(Span::styled(texto, estilo)))
                })
                .collect();

            let lista_tarefas = List::new(itens)
                .block(bloco_tarefas)
                .highlight_style(
                    Style::default()
                        .fg(cor_destaque)
                        .add_modifier(Modifier::BOLD),
                )
                .highlight_symbol("-> ");

            let mut estado_tarefas =
                ListState::default().with_selected(Some(app.tarefa_selecionada));
            frame.render_stateful_widget(lista_tarefas, paineis[1], &mut estado_tarefas);
        }
    } else {
        let bloco_vazio = Block::default()
            .title(" Conteúdo (.md) ")
            .borders(Borders::ALL)
            .border_style(borda_tarefas)
            .style(Style::default().bg(cor_fundo).fg(cor_texto));
        frame.render_widget(bloco_vazio, paineis[1]);
    }

    // Barra inferior: entrada/atalhos e seleção de tema

    let (titulo_rodape, linha_rodape) = match app.modo {
        Modo::NovoProjeto => (
            " Novo Projeto .md (←/→ Cursor | Del/Bksp Apaga | Enter Salva | Esc Cancela) "
                .to_string(),
            linha_input_com_cursor(
                &app.buffer_texto,
                app.cursor_pos,
                cor_texto,
                cor_destaque,
                cor_fundo,
            ),
        ),
        Modo::NovaTarefa => (
            " Nova Atividade (←/→ Cursor | Del/Bksp Apaga | Enter Salva | Esc Cancela) "
                .to_string(),
            linha_input_com_cursor(
                &app.buffer_texto,
                app.cursor_pos,
                cor_texto,
                cor_destaque,
                cor_fundo,
            ),
        ),
        Modo::EditarItem => (
            " Editando Item (←/→ Cursor | Del/Bksp Apaga | Enter Salva | Esc Cancela) ".to_string(),
            linha_input_com_cursor(
                &app.buffer_texto,
                app.cursor_pos,
                cor_texto,
                cor_destaque,
                cor_fundo,
            ),
        ),
        Modo::Normal | Modo::Popup => {
            let (fundo, texto, destaque) = app.tema.nomes();
            (
                format!(" Tustdo (~/.config/tustdo) | Tema: {fundo} / {texto} / {destaque} "),
                Line::from(
                    "Setas/hjkl: Mover | Tab: Subitem | Espaço: Marcar | [a]dd [e]dit [d]el [b]ackup [r]eload | [1][2][3] Cores | [q]Sair",
                ),
            )
        }
    };

    let rodape = Paragraph::new(linha_rodape).block(
        Block::default()
            .title(titulo_rodape)
            .borders(Borders::ALL)
            .border_style(Style::default().fg(cor_destaque))
            .style(Style::default().bg(cor_fundo).fg(cor_texto)),
    );
    frame.render_widget(rodape, layout_vertical[1]);

    // --- JANELA POPUP DE BACKUP ---
    if app.modo == Modo::Popup {
        if let Some(msg) = &app.mensagem_popup {
            let area_popup = area_centralizada(60, 26, frame.area());
            frame.render_widget(Clear, area_popup);

            let bloco_popup = Block::default()
                .title(" Backup dos Projetos ")
                .borders(Borders::ALL)
                .border_style(
                    Style::default()
                        .fg(cor_destaque)
                        .add_modifier(Modifier::BOLD),
                )
                .style(Style::default().bg(cor_fundo).fg(cor_texto));

            let texto_popup = Paragraph::new(format!("\n{msg}"))
                .alignment(Alignment::Center)
                .wrap(Wrap { trim: false })
                .block(bloco_popup);

            frame.render_widget(texto_popup, area_popup);
        }
    }
}
