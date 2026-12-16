use halogen::ResourceTenancy;
use halogen::tenancy::TenantOwnership;

struct Pages;

impl ResourceTenancy for Pages {
    fn tenant_ownership(&self) -> TenantOwnership {
        TenantOwnership::Undeclared
    }

    fn requires_tenant_subscription(&self) -> Option<bool> {
        None
    }
}

fn main() {}
