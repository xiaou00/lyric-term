use ratatui::{
    /* 引入 Ratatui 类型和应用状态，供终端渲染使用。 */
    layout::{Alignment, Rect}, /* 引入 Ratatui 类型和应用状态，供终端渲染使用。 */
    style::{Color, Modifier, Style}, /* 引入 Ratatui 类型和应用状态，供终端渲染使用。 */
    widgets::Paragraph,        /* 引入 Ratatui 类型和应用状态，供终端渲染使用。 */
    Frame,                     /* 引入 Ratatui 类型和应用状态，供终端渲染使用。 */
}; /* 引入 Ratatui 类型和应用状态，供终端渲染使用。 */

use crate::{AppState, LyricsState}; /* 引入 Ratatui 类型和应用状态，供终端渲染使用。 */

pub fn draw(f: &mut Frame, state: &AppState) {
    /* 定义 UI 渲染函数，把状态转换为终端画面。 */
    let area = f.area(); /* 创建局部变量，保存渲染区域、样式或当前歌词行。 */

    match &state.lyrics {
        /* 根据歌词加载状态选择不同的显示内容。 */
        LyricsState::Loading => render_centered(f, area, "Loading lyrics..."), /* 引入 Ratatui 类型和应用状态，供终端渲染使用。 */
        LyricsState::NotFound => render_centered(f, area, "No lyrics found."), /* 引入 Ratatui 类型和应用状态，供终端渲染使用。 */
        LyricsState::NotStarted => render_centered(f, area, "Waiting for track..."), /* 引入 Ratatui 类型和应用状态，供终端渲染使用。 */
        LyricsState::Found(lines) => render_synced(f, area, lines, state.position_ms()), /* 引入 Ratatui 类型和应用状态，供终端渲染使用。 */
    } /* 结束当前渲染代码块或函数作用域。 */
} /* 结束当前渲染代码块或函数作用域。 */

fn render_centered(f: &mut Frame, area: Rect, text: &str) {
    /* 定义 UI 渲染函数，把状态转换为终端画面。 */
    if area.height == 0 {
        /* 处理空区域、空歌词或当前行判断等边界情况。 */
        return; /* 当前条件下无需继续渲染，直接退出函数。 */
    } /* 结束当前渲染代码块或函数作用域。 */
    let y = area.y + area.height / 2; /* 创建局部变量，保存渲染区域、样式或当前歌词行。 */
    let p = Paragraph::new(text) /* 创建局部变量，保存渲染区域、样式或当前歌词行。 */
        .style(Style::default().fg(Color::Rgb(100, 100, 100))) /* 继续链式配置 Ratatui 组件样式或对齐方式。 */
        .alignment(Alignment::Center); /* 继续链式配置 Ratatui 组件样式或对齐方式。 */
    f.render_widget(
        /* 把构造好的文本组件绘制到指定屏幕矩形。 */
        p, /* 引入 Ratatui 类型和应用状态，供终端渲染使用。 */
        Rect {
            /* 执行本行的具体表达式或字段声明，是 UI 渲染逻辑的一部分。 */
            x: area.x, /* 执行本行的具体表达式或字段声明，是 UI 渲染逻辑的一部分。 */
            y,         /* 引入 Ratatui 类型和应用状态，供终端渲染使用。 */
            width: area.width, /* 执行本行的具体表达式或字段声明，是 UI 渲染逻辑的一部分。 */
            height: 1, /* 执行本行的具体表达式或字段声明，是 UI 渲染逻辑的一部分。 */
        }, /* 结束当前渲染代码块或函数作用域。 */
    ); /* 执行本行的具体表达式或字段声明，是 UI 渲染逻辑的一部分。 */
} /* 结束当前渲染代码块或函数作用域。 */

fn render_synced(f: &mut Frame, area: Rect, lines: &[(u128, String)], position_ms: u128) {
    /* 定义 UI 渲染函数，把状态转换为终端画面。 */
    if lines.is_empty() || area.height == 0 {
        /* 处理空区域、空歌词或当前行判断等边界情况。 */
        return; /* 当前条件下无需继续渲染，直接退出函数。 */
    } /* 结束当前渲染代码块或函数作用域。 */

    let active = lines /* 创建局部变量，保存渲染区域、样式或当前歌词行。 */
        .iter() /* 继续链式配置 Ratatui 组件样式或对齐方式。 */
        .enumerate() /* 继续链式配置 Ratatui 组件样式或对齐方式。 */
        .take_while(|(_, (t, _))| *t <= position_ms) /* 继续链式配置 Ratatui 组件样式或对齐方式。 */
        .last() /* 继续链式配置 Ratatui 组件样式或对齐方式。 */
        .map(|(i, _)| i as i32) /* 继续链式配置 Ratatui 组件样式或对齐方式。 */
        .unwrap_or(0); /* 继续链式配置 Ratatui 组件样式或对齐方式。 */

    let center_y = area.y as i32 + (area.height as i32 / 2); /* 创建局部变量，保存渲染区域、样式或当前歌词行。 */

    for row in 0..area.height as i32 {
        /* 遍历屏幕行，把附近歌词逐行绘制出来。 */
        let screen_y = area.y as i32 + row; /* 创建局部变量，保存渲染区域、样式或当前歌词行。 */
        let line_idx = active + (screen_y - center_y); /* 创建局部变量，保存渲染区域、样式或当前歌词行。 */

        if line_idx < 0 || line_idx >= lines.len() as i32 {
            /* 处理空区域、空歌词或当前行判断等边界情况。 */
            continue; /* 执行本行的具体表达式或字段声明，是 UI 渲染逻辑的一部分。 */
        } /* 结束当前渲染代码块或函数作用域。 */

        let (_, text) = &lines[line_idx as usize]; /* 创建局部变量，保存渲染区域、样式或当前歌词行。 */
        let is_active = line_idx == active; /* 创建局部变量，保存渲染区域、样式或当前歌词行。 */

        let style = if is_active {
            /* 创建局部变量，保存渲染区域、样式或当前歌词行。 */
            Style::default() /* 引入 Ratatui 类型和应用状态，供终端渲染使用。 */
                .fg(Color::Rgb(255, 255, 255)) /* 继续链式配置 Ratatui 组件样式或对齐方式。 */
                .add_modifier(Modifier::BOLD) /* 继续链式配置 Ratatui 组件样式或对齐方式。 */
        } else {
            /* 结束当前渲染代码块或函数作用域。 */
            let dist = (line_idx - active).unsigned_abs() as u32; /* 创建局部变量，保存渲染区域、样式或当前歌词行。 */
            let brightness = (100u32.saturating_sub(dist * 18)) as u8; /* 创建局部变量，保存渲染区域、样式或当前歌词行。 */
            Style::default().fg(Color::Rgb(brightness, brightness, brightness)) /* 引入 Ratatui 类型和应用状态，供终端渲染使用。 */
        }; /* 引入 Ratatui 类型和应用状态，供终端渲染使用。 */

        let p = Paragraph::new(text.clone()) /* 创建局部变量，保存渲染区域、样式或当前歌词行。 */
            .style(style) /* 继续链式配置 Ratatui 组件样式或对齐方式。 */
            .alignment(Alignment::Center); /* 继续链式配置 Ratatui 组件样式或对齐方式。 */

        f.render_widget(
            /* 把构造好的文本组件绘制到指定屏幕矩形。 */
            p, /* 引入 Ratatui 类型和应用状态，供终端渲染使用。 */
            Rect {
                /* 执行本行的具体表达式或字段声明，是 UI 渲染逻辑的一部分。 */
                x: area.x, /* 执行本行的具体表达式或字段声明，是 UI 渲染逻辑的一部分。 */
                y: screen_y as u16, /* 执行本行的具体表达式或字段声明，是 UI 渲染逻辑的一部分。 */
                width: area.width, /* 执行本行的具体表达式或字段声明，是 UI 渲染逻辑的一部分。 */
                height: 1, /* 执行本行的具体表达式或字段声明，是 UI 渲染逻辑的一部分。 */
            }, /* 结束当前渲染代码块或函数作用域。 */
        ); /* 执行本行的具体表达式或字段声明，是 UI 渲染逻辑的一部分。 */
    } /* 结束当前渲染代码块或函数作用域。 */
} /* 结束当前渲染代码块或函数作用域。 */
