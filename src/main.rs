use gpui::{
    App, AppContext, Bounds, Context, Image, ImageFormat as ImageF, IntoElement, ParentElement,
    QuitMode, Render, SharedString, Styled, TaskExt, Window, WindowBounds, WindowOptions, div, px,
    rgb, size,
};
use gpui_platform::application;
use image::ImageFormat;
use reqwest::{Response, redirect::Policy};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{self, AsyncBufReadExt, BufReader};
static APP_USER_AGENT: &str = concat!(env!("CARGO_PKG_NAME"), "/", env!("CARGO_PKG_VERSION"),);

struct Img {
    image: Arc<Image>,
}

impl Img {
    fn build(bytes: Vec<u8>, format: ImageFormat) -> io::Result<Self> {
        let format = match format {
            ImageFormat::Png => Some(ImageF::Png),
            ImageFormat::Jpeg => Some(ImageF::Jpeg),
            ImageFormat::Gif => Some(ImageF::Gif),
            ImageFormat::WebP => Some(ImageF::Webp),
            ImageFormat::Bmp => Some(ImageF::Bmp),
            ImageFormat::Tiff => Some(ImageF::Tiff),
            ImageFormat::Ico => Some(ImageF::Ico),
            _ => None,
        };
        if let Some(fm) = format {
            return Ok(Self {
                image: Arc::new(Image::from_bytes(fm, bytes)),
            });
        } else {
            Err(io::Error::other("Unsuported Format!"))
        }
    }
}

#[tokio::main]
async fn main() -> io::Result<()> {
    // getting url for testing only
    let stdin = io::stdin();
    let mut reader = BufReader::new(stdin);
    let mut query = String::new();

    reader.read_line(&mut query).await?;

    //getting response from Server
    let response = get_response(&query).await?;

    //getting raw bytes from response
    let bytes = get_raw_bytes(response).await?;

    //verifing imige format
    let format = get_encoding(&bytes).await?;
    dbg!(format);
    Ok(())
}

//creates reqwest client and send get request to server under choosen URL
async fn get_response(query: &str) -> io::Result<Response> {
    //creates client
    #[cfg(debug_assertions)]
    let client = reqwest::Client::builder()
        .user_agent(APP_USER_AGENT)
        .gzip(true)
        .zstd(true)
        .brotli(true)
        .deflate(true)
        .redirect(Policy::limited(20))
        .connection_verbose(true)
        .connect_timeout(Duration::from_secs(30))
        .read_timeout(Duration::from_secs(120))
        .timeout(Duration::from_secs(600))
        .build()
        .map_err(|e| io::Error::other(e))?;
    #[cfg(not(debug_assertions))]
    let client = reqwest::Client::builder()
        .user_agent(APP_USER_AGENT)
        .gzip(true)
        .zstd(true)
        .brotli(true)
        .deflate(true)
        .redirect(Policy::limited(20))
        .connection_verbose(false)
        .connect_timeout(Duration::from_secs(30))
        .read_timeout(Duration::from_secs(120))
        .timeout(Duration::from_secs(600))
        .build()
        .map_err(|e| io::Error::other(e))?;
    Ok(client
        .get(query)
        .send()
        .await
        .map_err(|e| io::Error::other(e))?)
}

// extracts response body as vector of bytes
async fn get_raw_bytes(response: Response) -> io::Result<Vec<u8>> {
    Ok(response
        .error_for_status()
        .map_err(|e| io::Error::other(e))?
        .bytes()
        .await
        .map_err(|e| io::Error::other(e))?
        .to_vec())
}
async fn get_encoding(bytes: &Vec<u8>) -> io::Result<ImageFormat> {
    match image::guess_format(bytes) {
        Ok(format) => return Ok(format),
        Err(e) => return Err(io::Error::other(e)),
    }
}
