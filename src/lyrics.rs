use anyhow::{Context, Result}; /* 引入当前文件后续代码需要使用的外部或内部符号。 */
use reqwest::StatusCode; /* 引入当前文件后续代码需要使用的外部或内部符号。 */
use serde::Deserialize; /* 引入当前文件后续代码需要使用的外部或内部符号。 */
use std::{sync::OnceLock, time::Duration}; /* 引入当前文件后续代码需要使用的外部或内部符号。 */

static LYRIC_CLIENT: OnceLock<reqwest::Client> = OnceLock::new(); /* 复用 LRCLIB HTTP 客户端，避免每次切歌都重新建立连接池。 */

#[derive(Deserialize)] /* 为紧随其后的 Rust 项目添加编译期属性或派生行为。 */
#[allow(non_snake_case)] /* 为紧随其后的 Rust 项目添加编译期属性或派生行为。 */
struct LrcResponse {
    /* 定义反序列化结构体，对应远程 API 返回字段。 */
    trackName: Option<String>, /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
    artistName: Option<String>, /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
    duration: Option<f64>,     /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
    syncedLyrics: Option<String>, /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
    plainLyrics: Option<String>, /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
} /* 结束当前函数、分支或结构定义的作用域。 */

// (timestamp_ms, text) /* 保留原有说明性注释，解释附近代码的数据含义。 */
pub type LyricLine = (u128, String); /* 定义公开类型别名，让歌词行的数据含义更清晰。 */

pub async fn fetch_lyrics(title: &str, artist: &str, duration_secs: f64) -> Result<Vec<LyricLine>> {
    /* 定义歌词查询、解析或辅助处理函数。 */
    let client = lyric_client()?; /* 复用全局 HTTP 客户端，减少 DNS/TLS/连接池初始化开销。 */

    let variants = query_variants(title, artist); /* 创建局部变量，保存请求、解析或评分过程中的中间数据。 */
    let mut last_error = None; /* 保存并发请求中的最后一个真实错误，用于全部失败时返回诊断信息。 */

    for (title, artist) in &variants {
        /* 遍历候选查询或歌词结果，逐一尝试匹配。 */
        let (exact_with_duration, search_by_fields) = tokio::join!(
            fetch_exact(client, title, artist, Some(duration_secs)),
            search_lyrics(client, title, artist, duration_secs)
        ); /* 并发执行精确查询和字段搜索，避免一个接口失败后才启动另一个接口。 */

        if let Some(lines) = first_success(exact_with_duration, search_by_fields, &mut last_error) {
            /* 优先使用本轮并发请求中最先解析出的可用歌词。 */
            return Ok(lines); /* 找到可用歌词后立即返回，避免继续请求。 */
        } /* 结束当前函数、分支或结构定义的作用域。 */
    } /* 结束当前函数、分支或结构定义的作用域。 */

    for (title, artist) in &variants {
        /* 遍历候选查询或歌词结果，逐一尝试匹配。 */
        let query = format!("{artist} {title}"); /* 构造通用搜索字符串，用于字段匹配失败后的兜底搜索。 */
        let (exact_without_duration, search_by_query) = tokio::join!(
            fetch_exact(client, title, artist, None),
            search_query(client, &query, duration_secs)
        ); /* 并发执行不带时长的精确查询和通用 query 搜索，降低 fallback 延迟。 */

        if let Some(lines) = first_success(exact_without_duration, search_by_query, &mut last_error)
        {
            /* 从兜底并发请求中取第一份可用歌词。 */
            return Ok(lines); /* 找到可用歌词后立即返回，避免继续请求。 */
        } /* 结束当前函数、分支或结构定义的作用域。 */
    } /* 结束当前函数、分支或结构定义的作用域。 */

    Err(last_error.unwrap_or_else(|| anyhow::anyhow!("no lyrics"))) /* 全部候选都失败时返回最后的真实错误或无歌词错误。 */
} /* 结束当前函数、分支或结构定义的作用域。 */

fn lyric_client() -> Result<&'static reqwest::Client> {
    /* 返回全局复用的 reqwest Client，让 HTTP 连接池跨歌曲复用。 */
    if let Some(client) = LYRIC_CLIENT.get() {
        /* 如果客户端已经初始化，直接复用现有连接池。 */
        return Ok(client); /* 返回已初始化的 HTTP client。 */
    } /* 结束当前函数、分支或结构定义的作用域。 */

    let client =
        reqwest::Client::builder() /* 创建局部变量，保存请求、解析或评分过程中的中间数据。 */
            .timeout(Duration::from_secs(10)) /* 保持原来的 10 秒请求超时，不缩短等待时间。 */
            // TODO: lrclib.net 2026-05-15 证书过期, 等对方续期后移除这行 /* 临时绕过过期证书. */
            .danger_accept_invalid_certs(true) /* 临时跳过证书验证, 等 lrclib 续期 Let's Encrypt 后删掉. */
            .build() /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
            .context("failed to build lyric client")?; /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
    let _ = LYRIC_CLIENT.set(client); /* 尝试写入全局缓存；并发初始化时失败也没关系。 */
    Ok(LYRIC_CLIENT.get().expect("lyric client initialized")) /* 返回刚初始化或其他任务抢先初始化的 client。 */
} /* 结束当前函数、分支或结构定义的作用域。 */

fn first_success(
    /* 从两个并发请求结果中挑出可用歌词，同时记录真实错误。 */
    left: Result<Option<Vec<LyricLine>>>,
    right: Result<Option<Vec<LyricLine>>>,
    last_error: &mut Option<anyhow::Error>,
) -> Option<Vec<LyricLine>> {
    /* 返回可用歌词；如果两个请求都没有歌词则返回 None。 */
    match left {
        /* 处理左侧请求结果。 */
        Ok(Some(lines)) => return Some(lines), /* 左侧请求拿到歌词时立即返回。 */
        Ok(None) => {}                         /* 左侧请求正常完成但没有命中歌词。 */
        Err(err) => *last_error = Some(err),   /* 左侧请求发生网络或 API 错误，保存诊断信息。 */
    } /* 结束当前函数、分支或结构定义的作用域。 */

    match right {
        /* 处理右侧请求结果。 */
        Ok(Some(lines)) => Some(lines), /* 右侧请求拿到歌词时返回歌词。 */
        Ok(None) => None,               /* 右侧请求也没有命中歌词。 */
        Err(err) => {
            /* 右侧请求发生错误时记录错误并返回空。 */
            *last_error = Some(err); /* 保存最后一次错误，供外层最终返回。 */
            None /* 当前并发组合没有可用歌词。 */
        } /* 结束当前函数、分支或结构定义的作用域。 */
    } /* 结束当前函数、分支或结构定义的作用域。 */
} /* 结束当前函数、分支或结构定义的作用域。 */

async fn fetch_exact(
    /* 定义歌词查询、解析或辅助处理函数。 */
    client: &reqwest::Client, /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
    title: &str,              /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
    artist: &str,             /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
    duration_secs: Option<f64>, /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
) -> Result<Option<Vec<LyricLine>>> {
    /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
    let mut query = vec![
        /* 创建局部变量，保存请求、解析或评分过程中的中间数据。 */
        ("track_name", title.to_owned()), /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
        ("artist_name", artist.to_owned()), /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
    ]; /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */

    if let Some(duration_secs) = duration_secs.filter(|duration| *duration > 0.0) {
        /* 根据查询结果或字段内容决定是否提前返回。 */
        query.push(("duration", duration_secs.round().to_string())); /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
    } /* 结束当前函数、分支或结构定义的作用域。 */

    let resp = client /* 创建局部变量，保存请求、解析或评分过程中的中间数据。 */
        .get("https://lrclib.net/api/get") /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
        .query(&query) /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
        .send() /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
        .await?; /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */

    if resp.status() == StatusCode::NOT_FOUND {
        /* 根据查询结果或字段内容决定是否提前返回。 */
        return Ok(None); /* 找到可用歌词后立即返回，避免继续请求。 */
    } /* 结束当前函数、分支或结构定义的作用域。 */

    if !resp.status().is_success() {
        /* 根据查询结果或字段内容决定是否提前返回。 */
        anyhow::bail!("lrclib returned {}", resp.status()); /* 引入当前文件后续代码需要使用的外部或内部符号。 */
    } /* 结束当前函数、分支或结构定义的作用域。 */

    let lrc: LrcResponse = resp.json().await?; /* 创建局部变量，保存请求、解析或评分过程中的中间数据。 */
    Ok(parse_response(&lrc, duration_secs.unwrap_or_default())) /* 返回成功结果，内部可能包含歌词行或空结果。 */
} /* 结束当前函数、分支或结构定义的作用域。 */

async fn search_lyrics(
    /* 定义歌词查询、解析或辅助处理函数。 */
    client: &reqwest::Client, /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
    title: &str,              /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
    artist: &str,             /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
    duration_secs: f64,       /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
) -> Result<Option<Vec<LyricLine>>> {
    /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
    let resp = client /* 创建局部变量，保存请求、解析或评分过程中的中间数据。 */
        .get("https://lrclib.net/api/search") /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
        .query(&[("track_name", title), ("artist_name", artist)]) /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
        .send() /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
        .await?; /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */

    if resp.status() == StatusCode::NOT_FOUND {
        /* 根据查询结果或字段内容决定是否提前返回。 */
        return Ok(None); /* 找到可用歌词后立即返回，避免继续请求。 */
    } /* 结束当前函数、分支或结构定义的作用域。 */

    if !resp.status().is_success() {
        /* 根据查询结果或字段内容决定是否提前返回。 */
        anyhow::bail!("lrclib returned {}", resp.status()); /* 引入当前文件后续代码需要使用的外部或内部符号。 */
    } /* 结束当前函数、分支或结构定义的作用域。 */

    let results: Vec<LrcResponse> = resp.json().await?; /* 创建局部变量，保存请求、解析或评分过程中的中间数据。 */
    let mut candidates: Vec<(u8, Vec<LyricLine>)> = results /* 创建局部变量，保存请求、解析或评分过程中的中间数据。 */
        .iter() /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
        .filter_map(|lrc| { /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
            let lines = parse_response(lrc, duration_secs)?; /* 创建局部变量，保存请求、解析或评分过程中的中间数据。 */
            Some((candidate_score(lrc, title, artist, duration_secs), lines)) /* 构造存在值，表示当前解析得到了可用歌词。 */
        }) /* 结束当前函数、分支或结构定义的作用域。 */
        .collect(); /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */

    candidates.sort_by_key(|(score, _)| *score); /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
    Ok(candidates.into_iter().next().map(|(_, lines)| lines)) /* 返回成功结果，内部可能包含歌词行或空结果。 */
} /* 结束当前函数、分支或结构定义的作用域。 */

async fn search_query(
    /* 定义歌词查询、解析或辅助处理函数。 */
    client: &reqwest::Client, /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
    query: &str,              /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
    duration_secs: f64,       /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
) -> Result<Option<Vec<LyricLine>>> {
    /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
    let resp = client /* 创建局部变量，保存请求、解析或评分过程中的中间数据。 */
        .get("https://lrclib.net/api/search") /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
        .query(&[("query", query)]) /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
        .send() /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
        .await?; /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */

    if resp.status() == StatusCode::NOT_FOUND {
        /* 根据查询结果或字段内容决定是否提前返回。 */
        return Ok(None); /* 找到可用歌词后立即返回，避免继续请求。 */
    } /* 结束当前函数、分支或结构定义的作用域。 */

    if !resp.status().is_success() {
        /* 根据查询结果或字段内容决定是否提前返回。 */
        anyhow::bail!("lrclib returned {}", resp.status()); /* 引入当前文件后续代码需要使用的外部或内部符号。 */
    } /* 结束当前函数、分支或结构定义的作用域。 */

    let results: Vec<LrcResponse> = resp.json().await?; /* 创建局部变量，保存请求、解析或评分过程中的中间数据。 */
    let mut candidates: Vec<(u8, Vec<LyricLine>)> = results /* 创建局部变量，保存请求、解析或评分过程中的中间数据。 */
        .iter() /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
        .filter_map(|lrc| { /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
            let lines = parse_response(lrc, duration_secs)?; /* 创建局部变量，保存请求、解析或评分过程中的中间数据。 */
            Some((query_candidate_score(lrc, duration_secs), lines)) /* 构造存在值，表示当前解析得到了可用歌词。 */
        }) /* 结束当前函数、分支或结构定义的作用域。 */
        .collect(); /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */

    candidates.sort_by_key(|(score, _)| *score); /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
    Ok(candidates.into_iter().next().map(|(_, lines)| lines)) /* 返回成功结果，内部可能包含歌词行或空结果。 */
} /* 结束当前函数、分支或结构定义的作用域。 */

fn parse_response(lrc: &LrcResponse, duration_secs: f64) -> Option<Vec<LyricLine>> {
    /* 定义歌词查询、解析或辅助处理函数。 */
    if let Some(text) = lrc /* 根据查询结果或字段内容决定是否提前返回。 */
        .syncedLyrics /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
        .as_deref() /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
        .filter(|text| !text.trim().is_empty())
    /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
    {
        /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
        let lines = parse_lrc(text); /* 创建局部变量，保存请求、解析或评分过程中的中间数据。 */
        if !lines.is_empty() {
            /* 根据查询结果或字段内容决定是否提前返回。 */
            return Some(lines); /* 找到可用歌词后立即返回，避免继续请求。 */
        } /* 结束当前函数、分支或结构定义的作用域。 */
    } /* 结束当前函数、分支或结构定义的作用域。 */

    let text = lrc.plainLyrics.as_deref()?.trim(); /* 创建局部变量，保存请求、解析或评分过程中的中间数据。 */
    if text.is_empty() {
        /* 根据查询结果或字段内容决定是否提前返回。 */
        return None; /* 找到可用歌词后立即返回，避免继续请求。 */
    } /* 结束当前函数、分支或结构定义的作用域。 */

    let lines: Vec<String> = text /* 创建局部变量，保存请求、解析或评分过程中的中间数据。 */
        .lines() /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
        .map(str::trim) /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
        .filter(|line| !line.is_empty()) /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
        .map(ToOwned::to_owned) /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
        .collect(); /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */

    if lines.is_empty() {
        /* 根据查询结果或字段内容决定是否提前返回。 */
        return None; /* 找到可用歌词后立即返回，避免继续请求。 */
    } /* 结束当前函数、分支或结构定义的作用域。 */

    let step_ms = if duration_secs > 0.0 {
        /* 创建局部变量，保存请求、解析或评分过程中的中间数据。 */
        ((duration_secs * 1000.0) / lines.len() as f64).max(1.0) as u128 /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
    } else {
        /* 结束当前函数、分支或结构定义的作用域。 */
        3_000 /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
    }; /* 引入当前文件后续代码需要使用的外部或内部符号。 */

    Some( /* 构造存在值，表示当前解析得到了可用歌词。 */
        lines /* 引入当前文件后续代码需要使用的外部或内部符号。 */
            .into_iter() /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
            .enumerate() /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
            .map(|(idx, line)| (idx as u128 * step_ms, line)) /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
            .collect(), /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
    ) /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
} /* 结束当前函数、分支或结构定义的作用域。 */

fn candidate_score(lrc: &LrcResponse, title: &str, artist: &str, duration_secs: f64) -> u8 {
    /* 定义歌词查询、解析或辅助处理函数。 */
    let mut score = 0; /* 创建局部变量，保存请求、解析或评分过程中的中间数据。 */

    if let Some(candidate_title) = &lrc.trackName {
        /* 根据查询结果或字段内容决定是否提前返回。 */
        if !eq_normalized(candidate_title, title) {
            /* 根据查询结果或字段内容决定是否提前返回。 */
            score += 3; /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
        } /* 结束当前函数、分支或结构定义的作用域。 */
    } /* 结束当前函数、分支或结构定义的作用域。 */

    if let Some(candidate_artist) = &lrc.artistName {
        /* 根据查询结果或字段内容决定是否提前返回。 */
        if !eq_normalized(candidate_artist, artist) {
            /* 根据查询结果或字段内容决定是否提前返回。 */
            score += 2; /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
        } /* 结束当前函数、分支或结构定义的作用域。 */
    } /* 结束当前函数、分支或结构定义的作用域。 */

    if let Some(candidate_duration) = lrc.duration {
        /* 根据查询结果或字段内容决定是否提前返回。 */
        if duration_secs > 0.0 && (candidate_duration - duration_secs).abs() > 3.0 {
            /* 根据查询结果或字段内容决定是否提前返回。 */
            score += 4; /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
        } /* 结束当前函数、分支或结构定义的作用域。 */
    } /* 结束当前函数、分支或结构定义的作用域。 */

    if lrc /* 根据查询结果或字段内容决定是否提前返回。 */
        .syncedLyrics /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
        .as_deref() /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
        .unwrap_or_default() /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
        .trim() /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
        .is_empty()
    /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
    {
        /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
        score += 1; /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
    } /* 结束当前函数、分支或结构定义的作用域。 */

    score /* 引入当前文件后续代码需要使用的外部或内部符号。 */
} /* 结束当前函数、分支或结构定义的作用域。 */

fn query_candidate_score(lrc: &LrcResponse, duration_secs: f64) -> u8 {
    /* 定义歌词查询、解析或辅助处理函数。 */
    let mut score = 0; /* 创建局部变量，保存请求、解析或评分过程中的中间数据。 */

    if let Some(candidate_duration) = lrc.duration {
        /* 根据查询结果或字段内容决定是否提前返回。 */
        if duration_secs > 0.0 && (candidate_duration - duration_secs).abs() > 5.0 {
            /* 根据查询结果或字段内容决定是否提前返回。 */
            score += 4; /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
        } /* 结束当前函数、分支或结构定义的作用域。 */
    } /* 结束当前函数、分支或结构定义的作用域。 */

    if lrc /* 根据查询结果或字段内容决定是否提前返回。 */
        .syncedLyrics /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
        .as_deref() /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
        .unwrap_or_default() /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
        .trim() /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
        .is_empty()
    /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
    {
        /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
        score += 1; /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
    } /* 结束当前函数、分支或结构定义的作用域。 */

    score /* 引入当前文件后续代码需要使用的外部或内部符号。 */
} /* 结束当前函数、分支或结构定义的作用域。 */

fn eq_normalized(left: &str, right: &str) -> bool {
    /* 定义歌词查询、解析或辅助处理函数。 */
    normalize(left) == normalize(right) /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
} /* 结束当前函数、分支或结构定义的作用域。 */

fn normalize(text: &str) -> String {
    /* 定义歌词查询、解析或辅助处理函数。 */
    text.chars() /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
        .filter(|c| c.is_alphanumeric()) /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
        .flat_map(char::to_lowercase) /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
        .collect() /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
} /* 结束当前函数、分支或结构定义的作用域。 */

fn query_variants(title: &str, artist: &str) -> Vec<(String, String)> {
    /* 定义歌词查询、解析或辅助处理函数。 */
    let raw_title = title.trim().to_owned(); /* 创建局部变量，保存请求、解析或评分过程中的中间数据。 */
    let raw_artist = artist.trim().to_owned(); /* 创建局部变量，保存请求、解析或评分过程中的中间数据。 */
    let clean_title = clean_title(title); /* 创建局部变量，保存请求、解析或评分过程中的中间数据。 */
    let clean_artist = clean_artist(artist); /* 创建局部变量，保存请求、解析或评分过程中的中间数据。 */

    let mut variants = Vec::new(); /* 创建局部变量，保存请求、解析或评分过程中的中间数据。 */
    push_unique_variant(&mut variants, raw_title, raw_artist); /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
    push_unique_variant(&mut variants, clean_title, clean_artist); /* 清洗 Spotify 元数据，提高 LRCLIB 查询命中率。 */
    variants /* 引入当前文件后续代码需要使用的外部或内部符号。 */
} /* 结束当前函数、分支或结构定义的作用域。 */

fn push_unique_variant(variants: &mut Vec<(String, String)>, title: String, artist: String) {
    /* 定义歌词查询、解析或辅助处理函数。 */
    if title.is_empty() || artist.is_empty() {
        /* 根据查询结果或字段内容决定是否提前返回。 */
        return; /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
    } /* 结束当前函数、分支或结构定义的作用域。 */

    if !variants.iter().any(|(existing_title, existing_artist)| { /* 根据查询结果或字段内容决定是否提前返回。 */
        existing_title == &title && existing_artist == &artist /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
    }) { /* 结束当前函数、分支或结构定义的作用域。 */
        variants.push((title, artist)); /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
    } /* 结束当前函数、分支或结构定义的作用域。 */
} /* 结束当前函数、分支或结构定义的作用域。 */

fn clean_title(title: &str) -> String {
    /* 定义歌词查询、解析或辅助处理函数。 */
    let title = title.split(" - ").next().unwrap_or(title); /* 创建局部变量，保存请求、解析或评分过程中的中间数据。 */
    strip_bracket_suffix(title).trim().to_owned() /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
} /* 结束当前函数、分支或结构定义的作用域。 */

fn clean_artist(artist: &str) -> String {
    /* 定义歌词查询、解析或辅助处理函数。 */
    artist /* 引入当前文件后续代码需要使用的外部或内部符号。 */
        .split(',') /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
        .next() /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
        .unwrap_or(artist) /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
        .split('&') /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
        .next() /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
        .unwrap_or(artist) /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
        .trim() /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
        .to_owned() /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
} /* 结束当前函数、分支或结构定义的作用域。 */

fn strip_bracket_suffix(text: &str) -> &str {
    /* 定义歌词查询、解析或辅助处理函数。 */
    let trimmed = text.trim(); /* 创建局部变量，保存请求、解析或评分过程中的中间数据。 */
    for marker in [" (", " ["] {
        /* 遍历候选查询或歌词结果，逐一尝试匹配。 */
        if let Some(idx) = trimmed.find(marker) {
            /* 根据查询结果或字段内容决定是否提前返回。 */
            return &trimmed[..idx]; /* 找到可用歌词后立即返回，避免继续请求。 */
        } /* 结束当前函数、分支或结构定义的作用域。 */
    } /* 结束当前函数、分支或结构定义的作用域。 */
    trimmed /* 引入当前文件后续代码需要使用的外部或内部符号。 */
} /* 结束当前函数、分支或结构定义的作用域。 */

fn parse_lrc(text: &str) -> Vec<LyricLine> {
    /* 定义歌词查询、解析或辅助处理函数。 */
    text.lines() /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
        .filter_map(|line| { /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
            let idx = line.find(']')?; /* 创建局部变量，保存请求、解析或评分过程中的中间数据。 */
            if !line.starts_with('[') || idx < 2 { /* 根据查询结果或字段内容决定是否提前返回。 */
                return None; /* 找到可用歌词后立即返回，避免继续请求。 */
            } /* 结束当前函数、分支或结构定义的作用域。 */
            let timestamp = &line[1..idx]; /* 创建局部变量，保存请求、解析或评分过程中的中间数据。 */
            let content = line[idx + 1..].trim().to_string(); /* 创建局部变量，保存请求、解析或评分过程中的中间数据。 */

            let parts: Vec<&str> = timestamp.split(':').collect(); /* 创建局部变量，保存请求、解析或评分过程中的中间数据。 */
            if parts.len() != 2 { /* 根据查询结果或字段内容决定是否提前返回。 */
                return None; /* 找到可用歌词后立即返回，避免继续请求。 */
            } /* 结束当前函数、分支或结构定义的作用域。 */
            let mins = parts[0].parse::<u64>().ok()?; /* 创建局部变量，保存请求、解析或评分过程中的中间数据。 */
            let secs_parts: Vec<&str> = parts[1].split('.').collect(); /* 创建局部变量，保存请求、解析或评分过程中的中间数据。 */
            let secs = secs_parts[0].parse::<u64>().ok()?; /* 创建局部变量，保存请求、解析或评分过程中的中间数据。 */
            let ms = if secs_parts.len() > 1 { /* 创建局部变量，保存请求、解析或评分过程中的中间数据。 */
                let s = secs_parts[1]; /* 创建局部变量，保存请求、解析或评分过程中的中间数据。 */
                let v = s.parse::<u64>().ok()?; /* 创建局部变量，保存请求、解析或评分过程中的中间数据。 */
                if s.len() == 2 { /* 根据查询结果或字段内容决定是否提前返回。 */
                    v * 10 /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
                } else { /* 结束当前函数、分支或结构定义的作用域。 */
                    v /* 引入当前文件后续代码需要使用的外部或内部符号。 */
                } /* 结束当前函数、分支或结构定义的作用域。 */
            } else { /* 结束当前函数、分支或结构定义的作用域。 */
                0 /* 执行本行的具体表达式或字段声明，是歌词查询逻辑的一部分。 */
            }; /* 引入当前文件后续代码需要使用的外部或内部符号。 */

            Some(((mins * 60_000 + secs * 1000 + ms) as u128, content)) /* 构造存在值，表示当前解析得到了可用歌词。 */
        }) /* 结束当前函数、分支或结构定义的作用域。 */
        .collect() /* 继续链式调用，配置 HTTP 请求或迭代器转换。 */
} /* 结束当前函数、分支或结构定义的作用域。 */
