use chrono::Local;
use flate2::Compression;
use flate2::write::GzEncoder;
use ratatui::style::Color;
use serde::{Deserialize, Serialize};
use std::env;
use std::fs::{self, File};
use std::io;
use std::path::PathBuf;
use tar::Builder;

pub const PALETA: &[(&str, Color)] = &[
    ("Preto Carvão", Color::Rgb(24, 24, 32)),
    ("Azul Noite", Color::Rgb(18, 28, 48)),
    ("Verde Floresta", Color::Rgb(20, 38, 28)),
    ("Branco Papel", Color::Rgb(245, 245, 240)),
    ("Cinza Claro", Color::Rgb(215, 220, 228)),
    ("Verde Menta", Color::Rgb(110, 231, 183)),
    ("Amarelo Ouro", Color::Rgb(250, 204, 21)),
    ("Ciano Elétrico", Color::Rgb(56, 189, 248)),
    ("Laranja Fogo", Color::Rgb(251, 146, 60)),
    ("Rosa Neon", Color::Rgb(244, 114, 182)),
];

#[derive(Clone)]
pub struct Tarefa {
    pub texto: String,
    pub concluida: bool,
    pub nivel: usize,
}

#[derive(Clone)]
pub struct Projeto {
    pub nome: String,
    pub tarefas: Vec<Tarefa>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Tema {
    pub fundo_idx: usize,
    pub texto_idx: usize,
    pub destaque_idx: usize,
}

impl Default for Tema {
    fn default() -> Self {
        Self {
            fundo_idx: 0,    // Padrão: Preto Carvão
            texto_idx: 4,    // Padrão: Cinza Claro
            destaque_idx: 5, // Padrão: Verde Menta
        }
    }
}

impl Tema {
    pub fn cor_fundo(&self) -> Color {
        PALETA[self.fundo_idx % PALETA.len()].1
    }

    pub fn cor_texto(&self) -> Color {
        PALETA[self.texto_idx % PALETA.len()].1
    }

    pub fn cor_destaque(&self) -> Color {
        PALETA[self.destaque_idx % PALETA.len()].1
    }

    pub fn nomes(&self) -> (&str, &str, &str) {
        (
            PALETA[self.fundo_idx % PALETA.len()].0,
            PALETA[self.texto_idx % PALETA.len()].0,
            PALETA[self.destaque_idx % PALETA.len()].0,
        )
    }
}

#[derive(PartialEq)]
pub enum Painel {
    Projetos,
    Tarefas,
}

#[derive(PartialEq)]
pub enum Modo {
    Normal,
    NovoProjeto,
    NovaTarefa,
    EditarItem,
    Popup,
}

pub fn pasta_home() -> PathBuf {
    env::var("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."))
}

pub fn pasta_config() -> PathBuf {
    let base = env::var("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| pasta_home().join(".config"));

    let dir = base.join("tustdo");
    let _ = fs::create_dir_all(&dir);
    dir
}

fn sanitizar_nome_arquivo(nome: &str) -> String {
    nome.trim()
        .trim_end_matches(".md")
        .replace(['/', '\\'], "-")
}

fn caminho_projeto(nome: &str) -> PathBuf {
    pasta_config().join(format!("{}.md", sanitizar_nome_arquivo(nome)))
}

fn parsear_markdown(conteudo: &str) -> Vec<Tarefa> {
    let mut tarefas = Vec::new();

    for linha in conteudo.lines() {
        if linha.trim().is_empty() {
            continue;
        }

        let mut espacos = 0usize;
        let mut tabs = 0usize;
        for ch in linha.chars() {
            match ch {
                ' ' => espacos += 1,
                '\t' => tabs += 1,
                _ => break,
            }
        }

        let nivel = (tabs + ((espacos + 2) / 4)).min(4);
        let mut texto = linha.trim();

        if let Some(resto) = texto
            .strip_prefix("- ")
            .or_else(|| texto.strip_prefix("* "))
            .or_else(|| texto.strip_prefix("+ "))
        {
            texto = resto.trim_start();
        }

        let (concluida, texto_final) = if let Some(resto) = texto.strip_prefix("[ ] ") {
            (false, resto)
        } else if let Some(resto) = texto
            .strip_prefix("[x] ")
            .or_else(|| texto.strip_prefix("[X] "))
        {
            (true, resto)
        } else if texto == "[ ]" {
            (false, "")
        } else if texto == "[x]" || texto == "[X]" {
            (true, "")
        } else {
            (false, texto)
        };

        if !texto_final.is_empty() {
            tarefas.push(Tarefa {
                texto: texto_final.to_string(),
                concluida,
                nivel,
            });
        }
    }

    tarefas
}

fn gerar_markdown(tarefas: &[Tarefa]) -> String {
    let mut linhas = Vec::with_capacity(tarefas.len());
    for t in tarefas {
        let recuo = "    ".repeat(t.nivel);
        let marca = if t.concluida { "x" } else { " " };
        linhas.push(format!("{recuo}- [{marca}] {}", t.texto));
    }
    if linhas.is_empty() {
        String::new()
    } else {
        format!("{}\n", linhas.join("\n"))
    }
}

fn carregar_projetos_do_disco() -> Vec<Projeto> {
    let dir = pasta_config();
    let Ok(entradas) = fs::read_dir(dir) else {
        return Vec::new();
    };

    let mut arquivos: Vec<PathBuf> = entradas
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().and_then(|s| s.to_str()) == Some("md"))
        .collect();

    arquivos.sort();

    arquivos
        .into_iter()
        .filter_map(|caminho| {
            let nome = caminho.file_stem()?.to_string_lossy().into_owned();
            let conteudo = fs::read_to_string(&caminho).unwrap_or_default();
            let tarefas = parsear_markdown(&conteudo);
            Some(Projeto { nome, tarefas })
        })
        .collect()
}

pub struct App {
    pub projetos: Vec<Projeto>,
    pub projeto_selecionado: usize,
    pub tarefa_selecionada: usize,
    pub painel_ativo: Painel,
    pub modo: Modo,
    pub buffer_texto: String,
    pub cursor_pos: usize,
    pub mensagem_popup: Option<String>,
    pub tema: Tema,
}

impl App {
    pub fn novo() -> Self {
        let caminho_tema = pasta_config().join("tema.json");
        let tema: Tema = fs::read_to_string(caminho_tema)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();

        let projetos = carregar_projetos_do_disco();
        let painel_ativo = if projetos.is_empty() {
            Painel::Projetos
        } else {
            Painel::Tarefas
        };

        Self {
            projetos,
            projeto_selecionado: 0,
            tarefa_selecionada: 0,
            painel_ativo,
            modo: Modo::Normal,
            buffer_texto: String::new(),
            cursor_pos: 0,
            mensagem_popup: None,
            tema,
        }
    }

    // Controle do Cursor de texto, seguro para UTF-8

    fn byte_index_cursor(&self) -> usize {
        self.buffer_texto
            .char_indices()
            .nth(self.cursor_pos)
            .map(|(idx, _)| idx)
            .unwrap_or(self.buffer_texto.len())
    }

    pub fn inserir_char(&mut self, c: char) {
        let idx = self.byte_index_cursor();
        self.buffer_texto.insert(idx, c);
        self.cursor_pos += 1;
    }

    pub fn apagar_antes_cursor(&mut self) {
        if self.cursor_pos > 0 {
            self.cursor_pos -= 1;
            let idx = self.byte_index_cursor();
            self.buffer_texto.remove(idx);
        }
    }

    pub fn apagar_no_cursor(&mut self) {
        let total = self.buffer_texto.chars().count();
        if self.cursor_pos < total {
            let idx = self.byte_index_cursor();
            self.buffer_texto.remove(idx);
        }
    }

    pub fn mover_cursor_esquerda(&mut self) {
        if self.cursor_pos > 0 {
            self.cursor_pos -= 1;
        }
    }

    pub fn mover_cursor_direita(&mut self) {
        let total = self.buffer_texto.chars().count();
        if self.cursor_pos < total {
            self.cursor_pos += 1;
        }
    }

    pub fn mover_cursor_inicio(&mut self) {
        self.cursor_pos = 0;
    }

    pub fn mover_cursor_fim(&mut self) {
        self.cursor_pos = self.buffer_texto.chars().count();
    }

    // Backup em .tar.gz

    pub fn criar_backup(&mut self) {
        let dir_origem = pasta_config();
        let dir_destino = pasta_home();
        let data = Local::now().format("%d-%m-%Y");
        let nome_arquivo = format!("backup-projetos-{data}.tar.gz");
        let caminho_backup = dir_destino.join(&nome_arquivo);

        let resultado: io::Result<usize> = (|| {
            let arquivo_gz = File::create(&caminho_backup)?;
            let encoder = GzEncoder::new(arquivo_gz, Compression::default());
            let mut tar = Builder::new(encoder);

            let mut qtd_md = 0usize;
            for entrada in fs::read_dir(&dir_origem)?.flatten() {
                let caminho = entrada.path();
                if caminho.is_file() {
                    let eh_md = caminho.extension().and_then(|s| s.to_str()) == Some("md");
                    let eh_tema = caminho.file_name().and_then(|s| s.to_str()) == Some("tema.json");
                    if eh_md || eh_tema {
                        if let Some(nome) = caminho.file_name() {
                            tar.append_path_with_name(&caminho, nome)?;
                            if eh_md {
                                qtd_md += 1;
                            }
                        }
                    }
                }
            }

            let encoder = tar.into_inner()?;
            encoder.finish()?;
            Ok(qtd_md)
        })();

        match resultado {
            Ok(qtd_md) => {
                self.mensagem_popup = Some(format!(
                    "Projetos salvos dentro do {nome_arquivo}\n({qtd_md} arquivo(s) .md salvos em ~/)\n\nPressione Enter ou Esc para fechar"
                ));
                self.modo = Modo::Popup;
            }
            Err(e) => {
                self.mensagem_popup = Some(format!(
                    "Falha ao gerar backup: {e}\n\nPressione Enter ou Esc para fechar"
                ));
                self.modo = Modo::Popup;
            }
        }
    }

    // Navegação e manipulação dos arquivos

    pub fn recarregar(&mut self) {
        let nome_atual = self
            .projetos
            .get(self.projeto_selecionado)
            .map(|p| p.nome.clone());

        self.projetos = carregar_projetos_do_disco();

        if self.projetos.is_empty() {
            self.projeto_selecionado = 0;
            self.tarefa_selecionada = 0;
            self.painel_ativo = Painel::Projetos;
            return;
        }

        if let Some(nome) = nome_atual {
            if let Some(pos) = self.projetos.iter().position(|p| p.nome == nome) {
                self.projeto_selecionado = pos;
            } else {
                self.projeto_selecionado = 0;
            }
        }

        if let Some(proj) = self.projetos.get(self.projeto_selecionado) {
            if self.tarefa_selecionada >= proj.tarefas.len() {
                self.tarefa_selecionada = proj.tarefas.len().saturating_sub(1);
            }
        }
    }

    pub fn salvar_tema(&self) {
        let caminho_tema = pasta_config().join("tema.json");
        if let Ok(json) = serde_json::to_string_pretty(&self.tema) {
            let _ = fs::write(caminho_tema, json);
        }
    }

    fn salvar_projeto_atual(&self) {
        if let Some(proj) = self.projetos.get(self.projeto_selecionado) {
            let caminho = caminho_projeto(&proj.nome);
            let conteudo = gerar_markdown(&proj.tarefas);
            let _ = fs::write(caminho, conteudo);
        }
    }

    pub fn mover_cima(&mut self) {
        match self.painel_ativo {
            Painel::Projetos => {
                if self.projeto_selecionado > 0 {
                    self.projeto_selecionado -= 1;
                    self.tarefa_selecionada = 0;
                }
            }
            Painel::Tarefas => {
                if self.tarefa_selecionada > 0 {
                    self.tarefa_selecionada -= 1;
                }
            }
        }
    }

    pub fn mover_baixo(&mut self) {
        match self.painel_ativo {
            Painel::Projetos => {
                if self.projeto_selecionado + 1 < self.projetos.len() {
                    self.projeto_selecionado += 1;
                    self.tarefa_selecionada = 0;
                }
            }
            Painel::Tarefas => {
                if let Some(proj) = self.projetos.get(self.projeto_selecionado) {
                    if self.tarefa_selecionada + 1 < proj.tarefas.len() {
                        self.tarefa_selecionada += 1;
                    }
                }
            }
        }
    }

    pub fn indentar(&mut self, delta: isize) {
        if self.painel_ativo != Painel::Tarefas {
            return;
        }
        if let Some(proj) = self.projetos.get_mut(self.projeto_selecionado) {
            if let Some(tarefa) = proj.tarefas.get_mut(self.tarefa_selecionada) {
                if delta > 0 && tarefa.nivel < 4 {
                    tarefa.nivel += 1;
                } else if delta < 0 && tarefa.nivel > 0 {
                    tarefa.nivel -= 1;
                }
                self.salvar_projeto_atual();
            }
        }
    }

    pub fn alternar_concluida(&mut self) {
        if self.painel_ativo == Painel::Projetos {
            if !self.projetos.is_empty() {
                self.painel_ativo = Painel::Tarefas;
            }
            return;
        }
        if let Some(proj) = self.projetos.get_mut(self.projeto_selecionado) {
            if let Some(tarefa) = proj.tarefas.get_mut(self.tarefa_selecionada) {
                tarefa.concluida = !tarefa.concluida;
                self.salvar_projeto_atual();
            }
        }
    }

    pub fn confirmar_texto(&mut self) {
        let texto = self.buffer_texto.trim().to_string();
        if !texto.is_empty() {
            match self.modo {
                Modo::NovoProjeto => {
                    let nome = sanitizar_nome_arquivo(&texto);
                    if !nome.is_empty() {
                        if let Some(pos) = self
                            .projetos
                            .iter()
                            .position(|p| p.nome.eq_ignore_ascii_case(&nome))
                        {
                            self.projeto_selecionado = pos;
                        } else {
                            let caminho = caminho_projeto(&nome);
                            let _ = fs::write(caminho, "");
                            self.projetos.push(Projeto {
                                nome,
                                tarefas: Vec::new(),
                            });
                            self.projeto_selecionado = self.projetos.len() - 1;
                        }
                        self.tarefa_selecionada = 0;
                        self.painel_ativo = Painel::Tarefas;
                    }
                }
                Modo::NovaTarefa => {
                    if let Some(proj) = self.projetos.get_mut(self.projeto_selecionado) {
                        let nivel_atual = proj
                            .tarefas
                            .get(self.tarefa_selecionada)
                            .map(|t| t.nivel)
                            .unwrap_or(0);

                        let nova = Tarefa {
                            texto,
                            concluida: false,
                            nivel: nivel_atual,
                        };

                        if proj.tarefas.is_empty() {
                            proj.tarefas.push(nova);
                            self.tarefa_selecionada = 0;
                        } else {
                            let pos = self.tarefa_selecionada + 1;
                            proj.tarefas.insert(pos, nova);
                            self.tarefa_selecionada = pos;
                        }
                    }
                    self.salvar_projeto_atual();
                }
                Modo::EditarItem => match self.painel_ativo {
                    Painel::Projetos => {
                        let novo_nome = sanitizar_nome_arquivo(&texto);
                        if !novo_nome.is_empty() {
                            if let Some(proj) = self.projetos.get_mut(self.projeto_selecionado) {
                                if proj.nome != novo_nome {
                                    let antigo = caminho_projeto(&proj.nome);
                                    let novo = caminho_projeto(&novo_nome);
                                    if !novo.exists() && fs::rename(antigo, novo).is_ok() {
                                        proj.nome = novo_nome;
                                    }
                                }
                            }
                        }
                    }
                    Painel::Tarefas => {
                        if let Some(proj) = self.projetos.get_mut(self.projeto_selecionado) {
                            if let Some(tarefa) = proj.tarefas.get_mut(self.tarefa_selecionada) {
                                tarefa.texto = texto;
                            }
                        }
                        self.salvar_projeto_atual();
                    }
                },
                Modo::Normal | Modo::Popup => {}
            }
        }
        self.buffer_texto.clear();
        self.cursor_pos = 0;
        self.modo = Modo::Normal;
    }

    pub fn deletar_selecionado(&mut self) {
        match self.painel_ativo {
            Painel::Projetos => {
                if !self.projetos.is_empty() {
                    let removido = self.projetos.remove(self.projeto_selecionado);
                    let _ = fs::remove_file(caminho_projeto(&removido.nome));
                    if self.projeto_selecionado >= self.projetos.len() && !self.projetos.is_empty()
                    {
                        self.projeto_selecionado = self.projetos.len() - 1;
                    }
                    self.tarefa_selecionada = 0;
                }
            }
            Painel::Tarefas => {
                if let Some(proj) = self.projetos.get_mut(self.projeto_selecionado) {
                    if !proj.tarefas.is_empty() {
                        proj.tarefas.remove(self.tarefa_selecionada);
                        if self.tarefa_selecionada >= proj.tarefas.len() && !proj.tarefas.is_empty()
                        {
                            self.tarefa_selecionada = proj.tarefas.len() - 1;
                        }
                    }
                }
                self.salvar_projeto_atual();
            }
        }
    }
}
