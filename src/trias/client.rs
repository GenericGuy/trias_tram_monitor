use anyhow::Result;

#[derive(Clone)]
pub struct TriasAPI {
    client: reqwest::Client,
    api_url: String,
}

impl TriasAPI {
    pub fn new(url: &str, timeout: u64) -> Self {
        Self {
            client: reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(timeout))
                .build()
                .expect("Failed to create reqwest client"),
            api_url: url.to_string(),
        }
    }

    async fn post(&self, payload: &str) -> Result<String> {
        let body = format!(
            r##"
            <Trias version="1.2">
                <ServiceRequest>
                    <RequestPayload>
                        {}
                    </RequestPayload>
                </ServiceRequest>
            </Trias>
            "##,
            payload
        );

        let res = self
            .client
            .post(&self.api_url)
            .header("Content-Type", "text/xml")
            .body(body)
            .send()
            .await?;

        Ok(res.error_for_status()?.text().await?)
    }

    pub async fn fetch_departures(&self, stop_point_ref: &str, num_fetch: usize) -> Result<String> {
        let payload = format!(
            r##"
            <StopEventRequest>
                <Location>
                    <LocationRef>
                        <StopPointRef>{}</StopPointRef>
                    </LocationRef>
                </Location>
                <Params>
                    <NumberOfResults>{}</NumberOfResults>
                    <IncludeRealtimeData>true</IncludeRealtimeData>
                </Params>
            </StopEventRequest>
            "##,
            quick_xml::escape::escape(stop_point_ref),
            num_fetch
        );

        self.post(&payload).await
    }

    pub async fn fetch_stop_points(&self, search_string: &str) -> Result<String> {
        let payload = format!(
            r##"
            <LocationInformationRequest>
                <InitialInput>
                    <LocationName>{}</LocationName>
                </InitialInput>
                <Restrictions>
                    <Type>stop</Type>
                </Restrictions>
            </LocationInformationRequest>
            "##,
            quick_xml::escape::escape(search_string),
        );

        self.post(&payload).await
    }
}
