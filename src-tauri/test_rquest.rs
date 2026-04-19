use rquest;
#[tokio::main]
async fn main() {
    let client = rquest::Client::builder()
        .impersonate(rquest::tls::Impersonate::Chrome130)
        .build().unwrap();
}
