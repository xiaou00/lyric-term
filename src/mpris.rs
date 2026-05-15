use anyhow::{Context, Result}; /* 引入 MPRIS、DBus 和集合类型，供播放器通信使用。 */
use std::collections::HashMap; /* 引入 MPRIS、DBus 和集合类型，供播放器通信使用。 */
use zbus::zvariant::OwnedValue; /* 引入 MPRIS、DBus 和集合类型，供播放器通信使用。 */
use zbus::{proxy, Connection}; /* 引入 MPRIS、DBus 和集合类型，供播放器通信使用。 */

#[proxy( /* 为 MPRIS proxy 或数据结构添加编译期生成能力。 */
    interface = "org.mpris.MediaPlayer2.Player", /* 执行本行的具体表达式或字段声明，是 MPRIS 读取流程的一部分。 */
    default_path = "/org/mpris/MediaPlayer2" /* 执行本行的具体表达式或字段声明，是 MPRIS 读取流程的一部分。 */
)] /* 执行本行的具体表达式或字段声明，是 MPRIS 读取流程的一部分。 */
trait MprisPlayer {
    /* 声明 DBus MPRIS Player 接口，zbus 会生成代理调用代码。 */
    #[zbus(property)] /* 为 MPRIS proxy 或数据结构添加编译期生成能力。 */
    fn metadata(&self) -> zbus::Result<HashMap<String, OwnedValue>>; /* 定义读取 MPRIS 元数据、位置或辅助解析的函数。 */

    #[zbus(property)] /* 为 MPRIS proxy 或数据结构添加编译期生成能力。 */
    fn position(&self) -> zbus::Result<i64>; /* 定义读取 MPRIS 元数据、位置或辅助解析的函数。 */

    #[zbus(property)] /* 为 MPRIS proxy 或数据结构添加编译期生成能力。 */
    fn playback_status(&self) -> zbus::Result<String>; /* 定义读取 MPRIS 元数据、位置或辅助解析的函数。 */
} /* 结束当前代码块或函数作用域。 */

#[derive(Debug, Clone, PartialEq)] /* 为 MPRIS proxy 或数据结构添加编译期生成能力。 */
pub struct TrackInfo {
    /* 定义公开结构体，向主程序提供曲目或客户端数据。 */
    pub title: String, /* 执行本行的具体表达式或字段声明，是 MPRIS 读取流程的一部分。 */
    pub artist: String, /* 执行本行的具体表达式或字段声明，是 MPRIS 读取流程的一部分。 */
    pub duration_secs: f64, /* 执行本行的具体表达式或字段声明，是 MPRIS 读取流程的一部分。 */
} /* 结束当前代码块或函数作用域。 */

pub struct MprisClient {
    /* 定义公开结构体，向主程序提供曲目或客户端数据。 */
    proxy: MprisPlayerProxy<'static>, /* 执行本行的具体表达式或字段声明，是 MPRIS 读取流程的一部分。 */
} /* 结束当前代码块或函数作用域。 */

impl MprisClient {
    /* 开始实现 MPRIS 客户端的连接和读取方法。 */
    pub async fn connect(player_name: &str) -> Result<Self> {
        /* 定义读取 MPRIS 元数据、位置或辅助解析的函数。 */
        let conn = Connection::session().await?; /* 创建局部变量，保存 DBus 返回值或解析后的字段。 */
        let dest = format!("org.mpris.MediaPlayer2.{}", player_name); /* 创建局部变量，保存 DBus 返回值或解析后的字段。 */
        let proxy =
            MprisPlayerProxy::builder(&conn) /* 创建局部变量，保存 DBus 返回值或解析后的字段。 */
                .destination(dest)? /* 继续链式调用，配置 DBus proxy 或转换数据。 */
                .build() /* 继续链式调用，配置 DBus proxy 或转换数据。 */
                .await /* 继续链式调用，配置 DBus proxy 或转换数据。 */
                .context("failed to connect to MPRIS player")?; /* 继续链式调用，配置 DBus proxy 或转换数据。 */
        Ok(Self { proxy }) /* 返回成功解析出的 MPRIS 数据。 */
    } /* 结束当前代码块或函数作用域。 */

    pub async fn track_info(&self) -> Result<TrackInfo> {
        /* 定义读取 MPRIS 元数据、位置或辅助解析的函数。 */
        let meta = self.proxy.metadata().await?; /* 创建局部变量，保存 DBus 返回值或解析后的字段。 */

        let title = extract_string(&meta, "xesam:title").unwrap_or_else(|| "Unknown".into()); /* 创建局部变量，保存 DBus 返回值或解析后的字段。 */
        let artist = extract_artist(&meta).unwrap_or_else(|| "Unknown".into()); /* 创建局部变量，保存 DBus 返回值或解析后的字段。 */
        let duration_us = extract_i64(&meta, "mpris:length").unwrap_or(0); /* 创建局部变量，保存 DBus 返回值或解析后的字段。 */
        let duration_secs = duration_us as f64 / 1_000_000.0; /* 创建局部变量，保存 DBus 返回值或解析后的字段。 */

        Ok(TrackInfo {
            /* 返回成功解析出的 MPRIS 数据。 */
            title,         /* 引入 MPRIS、DBus 和集合类型，供播放器通信使用。 */
            artist,        /* 引入 MPRIS、DBus 和集合类型，供播放器通信使用。 */
            duration_secs, /* 引入 MPRIS、DBus 和集合类型，供播放器通信使用。 */
        }) /* 结束当前代码块或函数作用域。 */
    } /* 结束当前代码块或函数作用域。 */

    // Returns (position_ms, is_playing) /* 保留原有说明性注释，解释 MPRIS 字段单位或结构。 */
    pub async fn position_and_status(&self) -> Result<(u128, bool)> {
        /* 定义读取 MPRIS 元数据、位置或辅助解析的函数。 */
        let pos_us = self.proxy.position().await?; /* 创建局部变量，保存 DBus 返回值或解析后的字段。 */
        let status = self.proxy.playback_status().await?; /* 创建局部变量，保存 DBus 返回值或解析后的字段。 */
        let pos_ms = (pos_us.max(0) as u64 / 1000) as u128; /* 创建局部变量，保存 DBus 返回值或解析后的字段。 */
        Ok((pos_ms, status == "Playing")) /* 返回成功解析出的 MPRIS 数据。 */
    } /* 结束当前代码块或函数作用域。 */

    pub async fn is_playing(&self) -> Result<bool> {
        /* 定义读取 MPRIS 元数据、位置或辅助解析的函数。 */
        let status = self.proxy.playback_status().await?; /* 创建局部变量，保存 DBus 返回值或解析后的字段。 */
        Ok(status == "Playing") /* 返回成功解析出的 MPRIS 数据。 */
    } /* 结束当前代码块或函数作用域。 */
} /* 结束当前代码块或函数作用域。 */

fn extract_string(meta: &HashMap<String, OwnedValue>, key: &str) -> Option<String> {
    /* 定义读取 MPRIS 元数据、位置或辅助解析的函数。 */
    let val = meta.get(key)?.clone(); /* 创建局部变量，保存 DBus 返回值或解析后的字段。 */
    let s: String = val.try_into().ok()?; /* 创建局部变量，保存 DBus 返回值或解析后的字段。 */
    Some(s) /* 表示成功从 MPRIS 元数据中取到字段。 */
} /* 结束当前代码块或函数作用域。 */

fn extract_artist(meta: &HashMap<String, OwnedValue>) -> Option<String> {
    /* 定义读取 MPRIS 元数据、位置或辅助解析的函数。 */
    use std::ops::Deref; /* 引入 MPRIS、DBus 和集合类型，供播放器通信使用。 */
    use zbus::zvariant::Value; /* 引入 MPRIS、DBus 和集合类型，供播放器通信使用。 */
    let val = meta.get("xesam:artist")?; /* 创建局部变量，保存 DBus 返回值或解析后的字段。 */
    // artists is as(s) — array of strings /* 保留原有说明性注释，解释 MPRIS 字段单位或结构。 */
    if let Value::Array(arr) = val.deref() {
        /* 根据解析结果判断是否返回有效艺人信息。 */
        let strings: Vec<String> = arr /* 创建局部变量，保存 DBus 返回值或解析后的字段。 */
            .iter() /* 继续链式调用，配置 DBus proxy 或转换数据。 */
            .filter_map(|v| {
                /* 继续链式调用，配置 DBus proxy 或转换数据。 */
                if let Value::Str(s) = v {
                    /* 根据解析结果判断是否返回有效艺人信息。 */
                    Some(s.as_str().to_string()) /* 表示成功从 MPRIS 元数据中取到字段。 */
                } else {
                    /* 结束当前代码块或函数作用域。 */
                    None /* 引入 MPRIS、DBus 和集合类型，供播放器通信使用。 */
                } /* 结束当前代码块或函数作用域。 */
            }) /* 结束当前代码块或函数作用域。 */
            .collect(); /* 继续链式调用，配置 DBus proxy 或转换数据。 */
        if !strings.is_empty() {
            /* 根据解析结果判断是否返回有效艺人信息。 */
            return Some(strings.join(", ")); /* 执行本行的具体表达式或字段声明，是 MPRIS 读取流程的一部分。 */
        } /* 结束当前代码块或函数作用域。 */
    } /* 结束当前代码块或函数作用域。 */
    None /* 引入 MPRIS、DBus 和集合类型，供播放器通信使用。 */
} /* 结束当前代码块或函数作用域。 */

fn extract_i64(meta: &HashMap<String, OwnedValue>, key: &str) -> Option<i64> {
    /* 定义读取 MPRIS 元数据、位置或辅助解析的函数。 */
    let val = meta.get(key)?.clone(); /* 创建局部变量，保存 DBus 返回值或解析后的字段。 */
    let n: i64 = val.try_into().ok()?; /* 创建局部变量，保存 DBus 返回值或解析后的字段。 */
    Some(n) /* 表示成功从 MPRIS 元数据中取到字段。 */
} /* 结束当前代码块或函数作用域。 */
