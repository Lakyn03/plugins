use proxy_wasm::traits::*;
use proxy_wasm::types::*;
use log;

proxy_wasm::main! {{
    proxy_wasm::set_log_level(LogLevel::Debug);
    proxy_wasm::set_root_context(|_| -> Box<dyn RootContext> {Box::new(UpstreamRoot)});
}}

struct UpstreamRoot;

impl Context for UpstreamRoot {}

impl RootContext for UpstreamRoot {
    fn create_http_context(&self, _context_id: u32) -> Option<Box<dyn HttpContext>> {
        Some(Box::new(UpstreamHttp))
    }

    fn get_type(&self) -> Option<ContextType> {
        Some(ContextType::HttpContext)
    }
}

struct UpstreamHttp;

impl Context for UpstreamHttp {}

impl HttpContext for UpstreamHttp {
    fn on_http_upstream_select(&mut self, last_state: LastUpstreamState) {
        let path = self.get_property(vec!["request", "path"]);

        match last_state {
            LastUpstreamState::Ok => {
                log::warn!("Last upstream was OK");
                return;
            },
            _ => log::warn!("The status of upstream is: {last_state:?}")
        }

        if let Some(path) = path {
            let port = match std::str::from_utf8(&path) {
                Ok("/1") => 8001,
                Ok("/2") => 8002,
                Ok("/3") => 8003,
                Ok("/4") => 8004,
                _ => 8001,
            };
            self.set_upstream("127.0.0.1", port);
        }
    }
}
