use super::Query;
use crate::error::Result;
/// 听歌识曲
/// 对应 Node.js module/audio_match.js
///
/// 注意: Node.js 版本直接通过 axios GET 请求外部接口，
/// Rust 版本同样直接发送 HTTP GET 请求。
use crate::request::{ApiClient, ApiResponse};

impl ApiClient {
    /// 听歌识曲
    /// 对应 /audio/match
    pub async fn audio_match(&self, query: &Query) -> Result<ApiResponse> {
        let duration = query.get_or("duration", "0");
        let audio_fp = query.get_or("audioFP", "");
        let encoded_fp = urlencoding::encode(&audio_fp);
        let url = format!(
            "https://interface.music.163.com/api/music/audio/match?sessionId=0123456789abcdef&algorithmCode=shazam_v2&duration={}&rawdata={}&times=1&decrypt=1",
            duration, encoded_fp
        );

        let res = self.client.get(&url).send().await?;
        let status = res.status().as_u16() as i64;
        let text = res.text().await?;
        let body = serde_json::from_str(&text).unwrap_or(serde_json::Value::String(text));

        Ok(ApiResponse {
            status,
            body,
            cookie: vec![],
        })
    }
}
