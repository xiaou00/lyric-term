mod lyrics; /* 声明并引入当前 crate 的内部模块。 */
mod mpris; /* 声明并引入当前 crate 的内部模块。 */
mod spotify; /* 声明并引入当前 crate 的内部模块。 */
mod ui; /* 声明并引入当前 crate 的内部模块。 */

use anyhow::Result; /* 引入当前文件后续代码需要使用的外部或内部符号。 */
use crossterm::{
    /* 引入当前文件后续代码需要使用的外部或内部符号。 */
    event::{self, Event, KeyCode}, /* 引入当前文件后续代码需要使用的外部或内部符号。 */
    execute,                       /* 引入当前文件后续代码需要使用的外部或内部符号。 */
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen}, /* 引入当前文件后续代码需要使用的外部或内部符号。 */
}; /* 引入当前文件后续代码需要使用的外部或内部符号。 */
use mpris::TrackInfo; /* 引入当前文件后续代码需要使用的外部或内部符号。 */
use ratatui::{backend::CrosstermBackend, Terminal}; /* 引入当前文件后续代码需要使用的外部或内部符号。 */
use std::{io, time::Duration}; /* 引入当前文件后续代码需要使用的外部或内部符号。 */
use tokio::{sync::mpsc, time}; /* 引入当前文件后续代码需要使用的外部或内部符号。 */

pub enum LyricsState {
    /* 定义可被其他模块使用的枚举类型，用来表达有限状态集合。 */
    NotStarted,                    /* 引入当前文件后续代码需要使用的外部或内部符号。 */
    Loading,                       /* 引入当前文件后续代码需要使用的外部或内部符号。 */
    Found(Vec<lyrics::LyricLine>), /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
    NotFound,                      /* 引入当前文件后续代码需要使用的外部或内部符号。 */
} /* 结束当前代码块，返回上一层作用域。 */

pub struct AppState {
    /* 定义可被其他模块读取或传递的数据结构。 */
    pub track: TrackInfo, /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
    pub lyrics: LyricsState, /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
    position_ms: u128,    /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
    is_playing: bool,     /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
} /* 结束当前代码块，返回上一层作用域。 */

impl AppState {
    /* 开始为类型实现方法，集中放置该类型的行为。 */
    pub fn position_ms(&self) -> u128 {
        /* 定义函数入口，封装一段可复用的业务逻辑。 */
        self.position_ms /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
    } /* 结束当前代码块，返回上一层作用域。 */

    pub fn set_playback(&mut self, pos_ms: u128, playing: bool) {
        /* 定义函数入口，封装一段可复用的业务逻辑。 */
        self.position_ms = pos_ms; /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
        self.is_playing = playing; /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
    } /* 结束当前代码块，返回上一层作用域。 */
} /* 结束当前代码块，返回上一层作用域。 */

impl Default for AppState {
    /* 开始为类型实现方法，集中放置该类型的行为。 */
    fn default() -> Self {
        /* 定义函数入口，封装一段可复用的业务逻辑。 */
        Self {
            /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
            track: TrackInfo {
                /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
                title: String::new(), /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
                artist: String::new(), /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
                duration_secs: 0.0,   /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
            }, /* 结束当前代码块，返回上一层作用域。 */
            lyrics: LyricsState::NotStarted, /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
            position_ms: 0, /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
            is_playing: false, /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
        } /* 结束当前代码块，返回上一层作用域。 */
    } /* 结束当前代码块，返回上一层作用域。 */
} /* 结束当前代码块，返回上一层作用域。 */

enum Msg {
    /* 定义当前模块内部使用的消息枚举，驱动异步事件流。 */
    TrackChanged {
        /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
        track: TrackInfo,  /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
        position_ms: u128, /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
        is_playing: bool,  /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
    }, /* 结束当前代码块，返回上一层作用域。 */
    Sync {
        /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
        position_ms: u128, /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
        is_playing: bool,  /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
    }, /* 结束当前代码块，返回上一层作用域。 */
    LyricsReady {
        /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
        request_id: u64,  /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
        track: TrackInfo, /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
        lines: Vec<lyrics::LyricLine>, /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
    }, /* 结束当前代码块，返回上一层作用域。 */
    LyricsNotFound {
        /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
        request_id: u64,  /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
        track: TrackInfo, /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
    }, /* 结束当前代码块，返回上一层作用域。 */
    Quit, /* 引入当前文件后续代码需要使用的外部或内部符号。 */
} /* 结束当前代码块，返回上一层作用域。 */

#[tokio::main] /* 为紧随其后的 Rust 项目添加编译期属性或派生行为。 */
async fn main() -> Result<()> {
    /* 定义函数入口，封装一段可复用的业务逻辑。 */
    let player_name = std::env::args().nth(1).unwrap_or_else(|| "spotatui".into()); /* 创建局部变量，保存后续计算或状态更新需要的数据。 */
    let client = mpris::MprisClient::connect(&player_name).await.ok(); /* 创建局部变量，保存后续计算或状态更新需要的数据。 */

    enable_raw_mode()?; /* 使用问号传播错误，失败时自动从当前函数返回。 */
    let mut stdout = io::stdout(); /* 创建局部变量，保存后续计算或状态更新需要的数据。 */
    execute!(stdout, EnterAlternateScreen)?; /* 使用问号传播错误，失败时自动从当前函数返回。 */
    let backend = CrosstermBackend::new(stdout); /* 创建局部变量，保存后续计算或状态更新需要的数据。 */
    let mut terminal = Terminal::new(backend)?; /* 创建局部变量，保存后续计算或状态更新需要的数据。 */

    let result = run(&mut terminal, client).await; /* 创建局部变量，保存后续计算或状态更新需要的数据。 */

    disable_raw_mode()?; /* 使用问号传播错误，失败时自动从当前函数返回。 */
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?; /* 使用问号传播错误，失败时自动从当前函数返回。 */

    result /* 引入当前文件后续代码需要使用的外部或内部符号。 */
} /* 结束当前代码块，返回上一层作用域。 */

async fn run<B: ratatui::backend::Backend>(
    /* 定义函数入口，封装一段可复用的业务逻辑。 */
    terminal: &mut Terminal<B>, /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
    client: Option<mpris::MprisClient>, /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
) -> Result<()> {
    /* 结束多行调用或集合字面量的参数列表。 */
    let (tx, mut rx) = mpsc::unbounded_channel::<Msg>(); /* 创建局部变量，保存后续计算或状态更新需要的数据。 */

    let tx_poll = tx.clone(); /* 创建局部变量，保存后续计算或状态更新需要的数据。 */
    match spotify::SpotifyClient::from_spotatui_config() {
        /* 按枚举或结果类型拆分不同情况，分别执行对应处理。 */
        Ok(spotify_client) => spawn_spotify_poll(spotify_client, tx_poll), /* 构造成功结果并把有效数据返回给调用方。 */
        Err(_) => {
            /* 构造错误结果并把失败原因交给调用方处理。 */
            let client = client.ok_or_else(|| {
                /* 创建局部变量，保存后续计算或状态更新需要的数据。 */
                anyhow::anyhow!("failed to connect through Spotify Web API or MPRIS")
                /* 引入当前文件后续代码需要使用的外部或内部符号。 */
            })?; /* 结束当前代码块，返回上一层作用域。 */
            spawn_mpris_poll(client, tx_poll); /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
        } /* 结束当前代码块，返回上一层作用域。 */
    } /* 结束当前代码块，返回上一层作用域。 */

    // Keyboard input /* 保留原有说明性注释，解释附近代码的设计意图。 */
    let tx_key = tx.clone(); /* 创建局部变量，保存后续计算或状态更新需要的数据。 */
    tokio::spawn(async move {
        /* 引入当前文件后续代码需要使用的外部或内部符号。 */
        loop {
            /* 进入循环，持续处理集合、消息或周期性任务。 */
            if event::poll(Duration::from_millis(50)).unwrap_or(false) {
                /* 根据条件分支执行逻辑，用于处理边界、错误或状态差异。 */
                if let Ok(Event::Key(key)) = event::read() {
                    /* 根据条件分支执行逻辑，用于处理边界、错误或状态差异。 */
                    if key.code == KeyCode::Char('q') || key.code == KeyCode::Esc {
                        /* 根据条件分支执行逻辑，用于处理边界、错误或状态差异。 */
                        let _ = tx_key.send(Msg::Quit); /* 创建局部变量，保存后续计算或状态更新需要的数据。 */
                        break; /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
                    } /* 结束当前代码块，返回上一层作用域。 */
                } /* 结束当前代码块，返回上一层作用域。 */
            } /* 结束当前代码块，返回上一层作用域。 */
        } /* 结束当前代码块，返回上一层作用域。 */
    }); /* 结束当前代码块，返回上一层作用域。 */

    let mut state = AppState::default(); /* 创建局部变量，保存后续计算或状态更新需要的数据。 */
    let mut draw_interval = time::interval(Duration::from_millis(50)); /* 创建局部变量，保存后续计算或状态更新需要的数据。 */
    let mut lyrics_request_id = 0u64; /* 创建局部变量，保存后续计算或状态更新需要的数据。 */

    loop {
        /* 进入循环，持续处理集合、消息或周期性任务。 */
        tokio::select! { /* 引入当前文件后续代码需要使用的外部或内部符号。 */
            _ = draw_interval.tick() => { /* 定义匹配分支或闭包映射关系，连接输入情况和处理结果。 */
                terminal.draw(|f| ui::draw(f, &state))?; /* 触发终端重绘，把当前应用状态渲染到屏幕。 */
            } /* 结束当前代码块，返回上一层作用域。 */
            msg = rx.recv() => { /* 定义匹配分支或闭包映射关系，连接输入情况和处理结果。 */
                match msg { /* 按枚举或结果类型拆分不同情况，分别执行对应处理。 */
                    Some(Msg::TrackChanged { track, position_ms, is_playing }) => { /* 构造存在值的 Option，用于表达成功解析到数据。 */
                        lyrics_request_id = lyrics_request_id.wrapping_add(1); /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
                        state.track = track.clone(); /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
                        state.lyrics = LyricsState::Loading; /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
                        state.set_playback(position_ms, is_playing); /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
                        spawn_lyrics_fetch(lyrics_request_id, track, tx.clone()); /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
                    } /* 结束当前代码块，返回上一层作用域。 */
                    Some(Msg::Sync { position_ms, is_playing }) => { /* 构造存在值的 Option，用于表达成功解析到数据。 */
                        state.set_playback(position_ms, is_playing); /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
                    } /* 结束当前代码块，返回上一层作用域。 */
                    Some(Msg::LyricsReady { request_id, track, lines }) => { /* 构造存在值的 Option，用于表达成功解析到数据。 */
                        if request_id == lyrics_request_id && same_track(&track, &state.track) { /* 根据条件分支执行逻辑，用于处理边界、错误或状态差异。 */
                            state.lyrics = LyricsState::Found(lines); /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
                        } /* 结束当前代码块，返回上一层作用域。 */
                    } /* 结束当前代码块，返回上一层作用域。 */
                    Some(Msg::LyricsNotFound { request_id, track }) => { /* 构造存在值的 Option，用于表达成功解析到数据。 */
                        if request_id == lyrics_request_id && same_track(&track, &state.track) { /* 根据条件分支执行逻辑，用于处理边界、错误或状态差异。 */
                            state.lyrics = LyricsState::NotFound; /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
                        } /* 结束当前代码块，返回上一层作用域。 */
                    } /* 结束当前代码块，返回上一层作用域。 */
                    Some(Msg::Quit) | None => break, /* 构造存在值的 Option，用于表达成功解析到数据。 */
                } /* 结束当前代码块，返回上一层作用域。 */
            } /* 结束当前代码块，返回上一层作用域。 */
        } /* 结束当前代码块，返回上一层作用域。 */
    } /* 结束当前代码块，返回上一层作用域。 */

    Ok(()) /* 构造成功结果并把有效数据返回给调用方。 */
} /* 结束当前代码块，返回上一层作用域。 */

fn spawn_spotify_poll(mut client: spotify::SpotifyClient, tx: mpsc::UnboundedSender<Msg>) {
    /* 定义函数入口，封装一段可复用的业务逻辑。 */
    tokio::spawn(async move {
        /* 引入当前文件后续代码需要使用的外部或内部符号。 */
        let mut last_track: Option<TrackInfo> = None; /* 创建局部变量，保存后续计算或状态更新需要的数据。 */
        let mut interval = time::interval(Duration::from_millis(500)); /* 创建局部变量，保存后续计算或状态更新需要的数据。 */
        loop {
            /* 进入循环，持续处理集合、消息或周期性任务。 */
            interval.tick().await; /* 等待异步操作完成，同时让出执行权给 Tokio 运行时。 */

            let Ok(Some(playback)) = client.playback_state().await else {
                /* 创建局部变量，保存后续计算或状态更新需要的数据。 */
                continue; /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
            }; /* 引入当前文件后续代码需要使用的外部或内部符号。 */
            if is_placeholder_track(&playback.track) {
                /* 根据条件分支执行逻辑，用于处理边界、错误或状态差异。 */
                continue; /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
            } /* 结束当前代码块，返回上一层作用域。 */

            let track_changed = last_track /* 创建局部变量，保存后续计算或状态更新需要的数据。 */
                .as_ref() /* 继续上一行的链式调用，逐步配置请求或迭代器。 */
                .map(|last| !same_track(last, &playback.track)) /* 继续上一行的链式调用，逐步配置请求或迭代器。 */
                .unwrap_or(true); /* 继续上一行的链式调用，逐步配置请求或迭代器。 */
            if track_changed {
                /* 根据条件分支执行逻辑，用于处理边界、错误或状态差异。 */
                last_track = Some(playback.track.clone()); /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
                let _ = tx.send(Msg::TrackChanged { /* 创建局部变量，保存后续计算或状态更新需要的数据。 */
                    track: playback.track, /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
                    position_ms: playback.position_ms, /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
                    is_playing: playback.is_playing, /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
                }); /* 结束当前代码块，返回上一层作用域。 */
                continue; /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
            } /* 结束当前代码块，返回上一层作用域。 */

            let _ = tx.send(Msg::Sync { /* 创建局部变量，保存后续计算或状态更新需要的数据。 */
                position_ms: playback.position_ms, /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
                is_playing: playback.is_playing, /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
            }); /* 结束当前代码块，返回上一层作用域。 */
        } /* 结束当前代码块，返回上一层作用域。 */
    }); /* 结束当前代码块，返回上一层作用域。 */
} /* 结束当前代码块，返回上一层作用域。 */

fn spawn_mpris_poll(client: mpris::MprisClient, tx: mpsc::UnboundedSender<Msg>) {
    /* 定义函数入口，封装一段可复用的业务逻辑。 */
    // MPRIS fallback: track changes and position sync every 100ms. /* 保留原有说明性注释，解释附近代码的设计意图。 */
    tokio::spawn(async move {
        /* 引入当前文件后续代码需要使用的外部或内部符号。 */
        let mut last_track: Option<TrackInfo> = None; /* 创建局部变量，保存后续计算或状态更新需要的数据。 */
        let mut interval = time::interval(Duration::from_millis(100)); /* 创建局部变量，保存后续计算或状态更新需要的数据。 */
        loop {
            /* 进入循环，持续处理集合、消息或周期性任务。 */
            interval.tick().await; /* 等待异步操作完成，同时让出执行权给 Tokio 运行时。 */

            let Ok(info) = client.track_info().await else {
                /* 创建局部变量，保存后续计算或状态更新需要的数据。 */
                continue; /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
            }; /* 引入当前文件后续代码需要使用的外部或内部符号。 */
            if is_placeholder_track(&info) {
                /* 根据条件分支执行逻辑，用于处理边界、错误或状态差异。 */
                continue; /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
            } /* 结束当前代码块，返回上一层作用域。 */

            let track_changed = last_track /* 创建局部变量，保存后续计算或状态更新需要的数据。 */
                .as_ref() /* 继续上一行的链式调用，逐步配置请求或迭代器。 */
                .map(|last| !same_track(last, &info)) /* 继续上一行的链式调用，逐步配置请求或迭代器。 */
                .unwrap_or(true); /* 继续上一行的链式调用，逐步配置请求或迭代器。 */
            if track_changed {
                /* 根据条件分支执行逻辑，用于处理边界、错误或状态差异。 */
                let is_first_track = last_track.is_none(); /* 创建局部变量，保存后续计算或状态更新需要的数据。 */
                last_track = Some(info.clone()); /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
                let (position_ms, is_playing) = if is_first_track {
                    /* 创建局部变量，保存后续计算或状态更新需要的数据。 */
                    client.position_and_status().await.unwrap_or((0, false)) /* 等待异步操作完成，同时让出执行权给 Tokio 运行时。 */
                } else {
                    /* 结束当前代码块，返回上一层作用域。 */
                    (0, client.is_playing().await.unwrap_or(false)) /* 等待异步操作完成，同时让出执行权给 Tokio 运行时。 */
                }; /* 引入当前文件后续代码需要使用的外部或内部符号。 */
                let _ = tx.send(Msg::TrackChanged {
                    /* 创建局部变量，保存后续计算或状态更新需要的数据。 */
                    track: info, /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
                    position_ms, /* 引入当前文件后续代码需要使用的外部或内部符号。 */
                    is_playing,  /* 引入当前文件后续代码需要使用的外部或内部符号。 */
                }); /* 结束当前代码块，返回上一层作用域。 */
                continue; /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
            } /* 结束当前代码块，返回上一层作用域。 */

            if let Ok((pos, playing)) = client.position_and_status().await {
                /* 根据条件分支执行逻辑，用于处理边界、错误或状态差异。 */
                let _ = tx.send(Msg::Sync {
                    /* 创建局部变量，保存后续计算或状态更新需要的数据。 */
                    position_ms: pos, /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
                    is_playing: playing, /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
                }); /* 结束当前代码块，返回上一层作用域。 */
            } /* 结束当前代码块，返回上一层作用域。 */
        } /* 结束当前代码块，返回上一层作用域。 */
    }); /* 结束当前代码块，返回上一层作用域。 */
} /* 结束当前代码块，返回上一层作用域。 */

fn spawn_lyrics_fetch(request_id: u64, track: TrackInfo, tx: mpsc::UnboundedSender<Msg>) {
    /* 定义函数入口，封装一段可复用的业务逻辑。 */
    tokio::spawn(async move {
        /* 引入当前文件后续代码需要使用的外部或内部符号。 */
        match fetch_lyrics_with_retries(&track).await {
            /* 按枚举或结果类型拆分不同情况，分别执行对应处理。 */
            Ok(lines) => {
                /* 构造成功结果并把有效数据返回给调用方。 */
                let _ = tx.send(Msg::LyricsReady {
                    /* 创建局部变量，保存后续计算或状态更新需要的数据。 */
                    request_id, /* 引入当前文件后续代码需要使用的外部或内部符号。 */
                    track,      /* 引入当前文件后续代码需要使用的外部或内部符号。 */
                    lines,      /* 引入当前文件后续代码需要使用的外部或内部符号。 */
                }); /* 结束当前代码块，返回上一层作用域。 */
            } /* 结束当前代码块，返回上一层作用域。 */
            Err(_) => {
                /* 构造错误结果并把失败原因交给调用方处理。 */
                let _ = tx.send(Msg::LyricsNotFound { request_id, track }); /* 创建局部变量，保存后续计算或状态更新需要的数据。 */
            } /* 结束当前代码块，返回上一层作用域。 */
        } /* 结束当前代码块，返回上一层作用域。 */
    }); /* 结束当前代码块，返回上一层作用域。 */
} /* 结束当前代码块，返回上一层作用域。 */

async fn fetch_lyrics_with_retries(track: &TrackInfo) -> Result<Vec<lyrics::LyricLine>> {
    /* 定义函数入口，封装一段可复用的业务逻辑。 */
    let mut last_error = None; /* 创建局部变量，保存后续计算或状态更新需要的数据。 */

    for attempt in 0..3 {
        /* 进入循环，持续处理集合、消息或周期性任务。 */
        match lyrics::fetch_lyrics(&track.title, &track.artist, track.duration_secs).await {
            /* 按枚举或结果类型拆分不同情况，分别执行对应处理。 */
            Ok(lines) => return Ok(lines), /* 构造成功结果并把有效数据返回给调用方。 */
            Err(err) => {
                /* 构造错误结果并把失败原因交给调用方处理。 */
                last_error = Some(err); /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
                if attempt < 2 {
                    /* 根据条件分支执行逻辑，用于处理边界、错误或状态差异。 */
                    time::sleep(Duration::from_millis(500 * (attempt + 1) as u64)).await;
                    /* 引入当前文件后续代码需要使用的外部或内部符号。 */
                } /* 结束当前代码块，返回上一层作用域。 */
            } /* 结束当前代码块，返回上一层作用域。 */
        } /* 结束当前代码块，返回上一层作用域。 */
    } /* 结束当前代码块，返回上一层作用域。 */

    Err(last_error.unwrap_or_else(|| anyhow::anyhow!("no lyrics"))) /* 构造错误结果并把失败原因交给调用方处理。 */
} /* 结束当前代码块，返回上一层作用域。 */

fn is_placeholder_track(track: &TrackInfo) -> bool {
    /* 定义函数入口，封装一段可复用的业务逻辑。 */
    track.title.trim().is_empty() /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
        || track.artist.trim().is_empty() /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
        || (track.title == "Unknown" && track.artist == "Unknown") /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
} /* 结束当前代码块，返回上一层作用域。 */

fn same_track(left: &TrackInfo, right: &TrackInfo) -> bool {
    /* 定义函数入口，封装一段可复用的业务逻辑。 */
    left.title == right.title /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
        && left.artist == right.artist /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
        && duration_close(left.duration_secs, right.duration_secs) /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
} /* 结束当前代码块，返回上一层作用域。 */

fn duration_close(left: f64, right: f64) -> bool {
    /* 定义函数入口，封装一段可复用的业务逻辑。 */
    left <= 0.0 || right <= 0.0 || (left - right).abs() <= 1.0 /* 执行本行的具体表达式或字段声明，是当前逻辑的一部分。 */
} /* 结束当前代码块，返回上一层作用域。 */
