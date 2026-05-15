use anyhow::{Context, Result}; /* 引入 HTTP、序列化、文件系统和路径处理能力。 */
use reqwest::{Client, StatusCode}; /* 引入 HTTP、序列化、文件系统和路径处理能力。 */
use serde::Deserialize; /* 引入 HTTP、序列化、文件系统和路径处理能力。 */
use std::{
    /* 引入 HTTP、序列化、文件系统和路径处理能力。 */
    fs,                    /* 引入 HTTP、序列化、文件系统和路径处理能力。 */
    path::{Path, PathBuf}, /* 引入 HTTP、序列化、文件系统和路径处理能力。 */
    time::Duration,        /* 引入 HTTP、序列化、文件系统和路径处理能力。 */
}; /* 引入 HTTP、序列化、文件系统和路径处理能力。 */

use crate::mpris::TrackInfo; /* 引入 HTTP、序列化、文件系统和路径处理能力。 */

pub struct SpotifyClient {
    /* 定义 Spotify API 客户端或响应数据结构。 */
    http: Client, /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
    client_id: String, /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
    client_secret: String, /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
    token: TokenCache, /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
} /* 结束当前函数、分支或结构定义的作用域。 */

#[derive(Debug, Deserialize)] /* 为结构体添加反序列化或调试能力。 */
struct PlayerResponse {
    /* 定义 Spotify API 客户端或响应数据结构。 */
    is_playing: bool, /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
    progress_ms: Option<u128>, /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
    item: Option<PlayerItem>, /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
} /* 结束当前函数、分支或结构定义的作用域。 */

#[derive(Debug, Deserialize)] /* 为结构体添加反序列化或调试能力。 */
struct PlayerItem {
    /* 定义 Spotify API 客户端或响应数据结构。 */
    name: String,     /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
    duration_ms: u64, /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
    artists: Vec<PlayerArtist>, /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
} /* 结束当前函数、分支或结构定义的作用域。 */

#[derive(Debug, Deserialize)] /* 为结构体添加反序列化或调试能力。 */
struct PlayerArtist {
    /* 定义 Spotify API 客户端或响应数据结构。 */
    name: String, /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
} /* 结束当前函数、分支或结构定义的作用域。 */

#[derive(Debug, Deserialize)] /* 为结构体添加反序列化或调试能力。 */
struct TokenCache {
    /* 定义 Spotify API 客户端或响应数据结构。 */
    access_token: String, /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
    expires_in: u64,      /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
    expires_at: Option<String>, /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
    refresh_token: String, /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
    scope: Option<String>, /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
} /* 结束当前函数、分支或结构定义的作用域。 */

#[derive(Debug, Deserialize)] /* 为结构体添加反序列化或调试能力。 */
struct RefreshResponse {
    /* 定义 Spotify API 客户端或响应数据结构。 */
    access_token: String, /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
    expires_in: u64,      /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
    refresh_token: Option<String>, /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
    scope: Option<String>, /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
} /* 结束当前函数、分支或结构定义的作用域。 */

pub struct PlaybackState {
    /* 定义 Spotify API 客户端或响应数据结构。 */
    pub track: TrackInfo, /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
    pub position_ms: u128, /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
    pub is_playing: bool, /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
} /* 结束当前函数、分支或结构定义的作用域。 */

impl SpotifyClient {
    /* 开始实现 Spotify 客户端的配置读取和 API 调用。 */
    pub fn from_spotatui_config() -> Result<Self> {
        /* 定义 Spotify 配置读取、播放状态请求或辅助函数。 */
        let config_dir = home_dir()?.join(".config/spotatui"); /* 创建局部变量，保存配置、token、HTTP 响应或解析结果。 */
        let client_config = read_simple_yaml(&config_dir.join("client.yml")) /* 创建局部变量，保存配置、token、HTTP 响应或解析结果。 */
            .context("failed to read spotatui client.yml")?; /* 继续链式调用，配置 HTTP 请求、路径过滤或迭代转换。 */
        let token_path = /* 创建局部变量，保存配置、token、HTTP 响应或解析结果。 */
            find_token_cache(&config_dir).context("failed to find spotatui token cache")?; /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
        let token: TokenCache = serde_json::from_str(&fs::read_to_string(&token_path)?) /* 创建局部变量，保存配置、token、HTTP 响应或解析结果。 */
            .context("invalid token cache")?; /* 继续链式调用，配置 HTTP 请求、路径过滤或迭代转换。 */

        Ok(Self {
            /* 返回 Spotify API 调用或解析得到的成功结果。 */
            http: Client::builder().timeout(Duration::from_secs(10)).build()?, /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
            client_id: required_config(&client_config, "client_id")?.to_owned(), /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
            client_secret: required_config(&client_config, "client_secret")?.to_owned(), /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
            token, /* 引入 HTTP、序列化、文件系统和路径处理能力。 */
        }) /* 结束当前函数、分支或结构定义的作用域。 */
    } /* 结束当前函数、分支或结构定义的作用域。 */

    pub async fn playback_state(&mut self) -> Result<Option<PlaybackState>> {
        /* 定义 Spotify 配置读取、播放状态请求或辅助函数。 */
        match self.request_playback().await {
            /* 根据请求结果决定直接返回、刷新 token 或传递错误。 */
            Ok(state) => Ok(state), /* 返回 Spotify API 调用或解析得到的成功结果。 */
            Err(err) if is_unauthorized(&err) => {
                /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
                self.refresh_token().await?; /* 等待 Spotify 网络请求完成。 */
                self.request_playback().await /* 等待 Spotify 网络请求完成。 */
            } /* 结束当前函数、分支或结构定义的作用域。 */
            Err(err) => Err(err), /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
        } /* 结束当前函数、分支或结构定义的作用域。 */
    } /* 结束当前函数、分支或结构定义的作用域。 */

    async fn request_playback(&self) -> Result<Option<PlaybackState>> {
        /* 定义 Spotify 配置读取、播放状态请求或辅助函数。 */
        let resp = self /* 创建局部变量，保存配置、token、HTTP 响应或解析结果。 */
            .http /* 继续链式调用，配置 HTTP 请求、路径过滤或迭代转换。 */
            .get("https://api.spotify.com/v1/me/player") /* 继续链式调用，配置 HTTP 请求、路径过滤或迭代转换。 */
            .bearer_auth(&self.token.access_token) /* 继续链式调用，配置 HTTP 请求、路径过滤或迭代转换。 */
            .send() /* 继续链式调用，配置 HTTP 请求、路径过滤或迭代转换。 */
            .await?; /* 继续链式调用，配置 HTTP 请求、路径过滤或迭代转换。 */

        if resp.status() == StatusCode::NO_CONTENT {
            /* 判断 HTTP 状态、字段存在性或配置是否有效。 */
            return Ok(None); /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
        } /* 结束当前函数、分支或结构定义的作用域。 */

        if resp.status() == StatusCode::UNAUTHORIZED {
            /* 判断 HTTP 状态、字段存在性或配置是否有效。 */
            anyhow::bail!("spotify unauthorized"); /* 引入 HTTP、序列化、文件系统和路径处理能力。 */
        } /* 结束当前函数、分支或结构定义的作用域。 */

        if !resp.status().is_success() {
            /* 判断 HTTP 状态、字段存在性或配置是否有效。 */
            anyhow::bail!("spotify returned {}", resp.status()); /* 引入 HTTP、序列化、文件系统和路径处理能力。 */
        } /* 结束当前函数、分支或结构定义的作用域。 */

        let playback: PlayerResponse = resp.json().await?; /* 创建局部变量，保存配置、token、HTTP 响应或解析结果。 */
        let Some(item) = playback.item else {
            /* 创建局部变量，保存配置、token、HTTP 响应或解析结果。 */
            return Ok(None); /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
        }; /* 引入 HTTP、序列化、文件系统和路径处理能力。 */

        Ok(Some(PlaybackState { /* 返回 Spotify API 调用或解析得到的成功结果。 */
            track: TrackInfo { /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
                title: item.name, /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
                artist: item /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
                    .artists /* 继续链式调用，配置 HTTP 请求、路径过滤或迭代转换。 */
                    .into_iter() /* 继续链式调用，配置 HTTP 请求、路径过滤或迭代转换。 */
                    .map(|artist| artist.name) /* 继续链式调用，配置 HTTP 请求、路径过滤或迭代转换。 */
                    .collect::<Vec<_>>() /* 继续链式调用，配置 HTTP 请求、路径过滤或迭代转换。 */
                    .join(", "), /* 继续链式调用，配置 HTTP 请求、路径过滤或迭代转换。 */
                duration_secs: item.duration_ms as f64 / 1000.0, /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
            }, /* 结束当前函数、分支或结构定义的作用域。 */
            position_ms: playback.progress_ms.unwrap_or_default(), /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
            is_playing: playback.is_playing, /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
        })) /* 结束当前函数、分支或结构定义的作用域。 */
    } /* 结束当前函数、分支或结构定义的作用域。 */

    async fn refresh_token(&mut self) -> Result<()> {
        /* 定义 Spotify 配置读取、播放状态请求或辅助函数。 */
        let resp = self /* 创建局部变量，保存配置、token、HTTP 响应或解析结果。 */
            .http /* 继续链式调用，配置 HTTP 请求、路径过滤或迭代转换。 */
            .post("https://accounts.spotify.com/api/token") /* 继续链式调用，配置 HTTP 请求、路径过滤或迭代转换。 */
            .basic_auth(&self.client_id, Some(&self.client_secret)) /* 继续链式调用，配置 HTTP 请求、路径过滤或迭代转换。 */
            .form(&[ /* 继续链式调用，配置 HTTP 请求、路径过滤或迭代转换。 */
                ("grant_type", "refresh_token"), /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
                ("refresh_token", &self.token.refresh_token), /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
            ]) /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
            .send() /* 继续链式调用，配置 HTTP 请求、路径过滤或迭代转换。 */
            .await?; /* 继续链式调用，配置 HTTP 请求、路径过滤或迭代转换。 */

        if !resp.status().is_success() {
            /* 判断 HTTP 状态、字段存在性或配置是否有效。 */
            anyhow::bail!("spotify token refresh returned {}", resp.status()); /* 引入 HTTP、序列化、文件系统和路径处理能力。 */
        } /* 结束当前函数、分支或结构定义的作用域。 */

        let refreshed: RefreshResponse = resp.json().await?; /* 创建局部变量，保存配置、token、HTTP 响应或解析结果。 */
        self.token.access_token = refreshed.access_token; /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
        self.token.expires_in = refreshed.expires_in; /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
        if let Some(refresh_token) = refreshed.refresh_token {
            /* 判断 HTTP 状态、字段存在性或配置是否有效。 */
            self.token.refresh_token = refresh_token; /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
        } /* 结束当前函数、分支或结构定义的作用域。 */
        if let Some(scope) = refreshed.scope {
            /* 判断 HTTP 状态、字段存在性或配置是否有效。 */
            self.token.scope = Some(scope); /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
        } /* 结束当前函数、分支或结构定义的作用域。 */
        self.token.expires_at = None; /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
        Ok(()) /* 返回 Spotify API 调用或解析得到的成功结果。 */
    } /* 结束当前函数、分支或结构定义的作用域。 */
} /* 结束当前函数、分支或结构定义的作用域。 */

fn is_unauthorized(err: &anyhow::Error) -> bool {
    /* 定义 Spotify 配置读取、播放状态请求或辅助函数。 */
    err.to_string().contains("spotify unauthorized") /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
} /* 结束当前函数、分支或结构定义的作用域。 */

fn home_dir() -> Result<PathBuf> {
    /* 定义 Spotify 配置读取、播放状态请求或辅助函数。 */
    std::env::var_os("HOME") /* 引入 HTTP、序列化、文件系统和路径处理能力。 */
        .map(PathBuf::from) /* 继续链式调用，配置 HTTP 请求、路径过滤或迭代转换。 */
        .context("HOME is not set") /* 继续链式调用，配置 HTTP 请求、路径过滤或迭代转换。 */
} /* 结束当前函数、分支或结构定义的作用域。 */

fn find_token_cache(config_dir: &Path) -> Result<PathBuf> {
    /* 定义 Spotify 配置读取、播放状态请求或辅助函数。 */
    fs::read_dir(config_dir)? /* 引入 HTTP、序列化、文件系统和路径处理能力。 */
        .filter_map(Result::ok) /* 继续链式调用，配置 HTTP 请求、路径过滤或迭代转换。 */
        .map(|entry| entry.path()) /* 继续链式调用，配置 HTTP 请求、路径过滤或迭代转换。 */
        .find(|path| { /* 继续链式调用，配置 HTTP 请求、路径过滤或迭代转换。 */
            path.file_name() /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
                .and_then(|name| name.to_str()) /* 继续链式调用，配置 HTTP 请求、路径过滤或迭代转换。 */
                .is_some_and(|name| { /* 继续链式调用，配置 HTTP 请求、路径过滤或迭代转换。 */
                    name.starts_with(".spotify_token_cache") && name.ends_with(".json") /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
                }) /* 结束当前函数、分支或结构定义的作用域。 */
        }) /* 结束当前函数、分支或结构定义的作用域。 */
        .context("spotatui token cache not found") /* 继续链式调用，配置 HTTP 请求、路径过滤或迭代转换。 */
} /* 结束当前函数、分支或结构定义的作用域。 */

fn read_simple_yaml(path: &Path) -> Result<Vec<(String, String)>> {
    /* 定义 Spotify 配置读取、播放状态请求或辅助函数。 */
    let text = fs::read_to_string(path)?; /* 创建局部变量，保存配置、token、HTTP 响应或解析结果。 */
    Ok(text /* 返回 Spotify API 调用或解析得到的成功结果。 */
        .lines() /* 继续链式调用，配置 HTTP 请求、路径过滤或迭代转换。 */
        .filter_map(|line| { /* 继续链式调用，配置 HTTP 请求、路径过滤或迭代转换。 */
            let (key, value) = line.split_once(':')?; /* 创建局部变量，保存配置、token、HTTP 响应或解析结果。 */
            Some(( /* 构造存在值，表示找到了播放状态或配置字段。 */
                key.trim().to_owned(), /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
                value.trim().trim_matches('"').to_owned(), /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
            )) /* 执行本行的具体表达式或字段声明，是 Spotify 直连逻辑的一部分。 */
        }) /* 结束当前函数、分支或结构定义的作用域。 */
        .collect()) /* 继续链式调用，配置 HTTP 请求、路径过滤或迭代转换。 */
} /* 结束当前函数、分支或结构定义的作用域。 */

fn required_config<'a>(config: &'a [(String, String)], key: &str) -> Result<&'a str> {
    /* 定义 Spotify 配置读取、播放状态请求或辅助函数。 */
    config /* 引入 HTTP、序列化、文件系统和路径处理能力。 */
        .iter() /* 继续链式调用，配置 HTTP 请求、路径过滤或迭代转换。 */
        .find_map(|(candidate_key, value)| (candidate_key == key).then_some(value.as_str())) /* 继续链式调用，配置 HTTP 请求、路径过滤或迭代转换。 */
        .filter(|value| !value.is_empty()) /* 继续链式调用，配置 HTTP 请求、路径过滤或迭代转换。 */
        .with_context(|| format!("missing {key} in spotatui client.yml")) /* 继续链式调用，配置 HTTP 请求、路径过滤或迭代转换。 */
} /* 结束当前函数、分支或结构定义的作用域。 */
