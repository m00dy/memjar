use rquest;
#[allow(dead_code)]
fn test() {
    let _client = rquest::Client::builder()
        .impersonate(rquest::tls::Impersonate::Chrome130);
}
