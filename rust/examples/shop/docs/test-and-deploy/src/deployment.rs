//! Samples for docs/test-and-deploy/deployment.md.

pub mod trust_load_balancer_hosts {
    //#region test-and-deploy/deployment/3
    use laravel::Application;
    use laravel::foundation::ApplicationBuilder;

    pub fn configure() -> ApplicationBuilder {
        Application::configure().with_middleware(|middleware, _| {
            middleware.trust_proxies(["10.0.0.0/8"]);
            middleware.trust_hosts(["shop.example.com", "*.shop.example.com"]);
        })
    }
    //#endregion test-and-deploy/deployment/3
}
