use tokio::io::{self, AsyncBufReadExt, BufReader};
#[tokio::main]
async fn main() -> io::Result<()> {
    // getting url for testing only
    let stdin = io::stdin();
    let mut reader = BufReader::new(stdin);
    let mut query = String::new();

    reader.read_line(&mut query).await?;

    Ok(())
}

async fn get_raw_bytes(query: &str) -> io::Result<Vec<u8>> {
    let bytes = reqwest::get(query)
        .await
        .and_then(|r| r.error_for_status())
        .map_err(io::Error::other)?
        .bytes()
        .await
        .map_err(io::Error::other)?
        .to_vec();
    Ok(bytes)
}
