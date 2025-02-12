use amadou_common_api::{ApiTrait, Greet, GreetRet};

pub struct ApiClient {
  reqwest_client: reqwest::Client,
  url: String,
}

impl ApiClient {
  pub fn new(url: &str) -> Self {
    Self {
      reqwest_client: reqwest::Client::new(),
      url: url.to_owned(),
    }
  }

  pub async fn call<T: ApiTrait>(&self, c: T) -> eyre::Result<T::Ret> {
    let c = c.into_call();
    let body = borsh::to_vec(&c)?;

    let mut retry = 1;
    let res = loop {
      match self.reqwest_client
        .post(&self.url)
        .body(body.clone())
        .send()
        .await {
          Err(e) if e.is_request() && retry != 0 => {
            println!("request failed: {:#}", e); // TODO tracing
            retry -= 1;
          },
          e => break e,
        }
    }?;
    
    // TODO handle 404 and similar
    let body = res.bytes().await?;
    let ret = borsh::from_slice(&body)?;
    Ok(ret)
  }
}

pub struct Client {
  api_client: ApiClient,
}

impl Client {
  pub fn new(host: &str, port: u16) -> Self {
    Self {
      api_client: ApiClient::new(&format!("http://{host}:{port}/api")),
    }
  }

  pub async fn greet(&self, name: &str) -> eyre::Result<String> {
    let GreetRet { message } = self.api_client.call(
      Greet {
        name: name.to_owned(),
      }
    ).await?;

    Ok(message)
  }
}