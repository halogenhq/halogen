use halogen::macro_support::ResourceTenancy;
use halogen::tenancy::TenantOwnership;

struct Pages;

impl ResourceTenancy for Pages {
    fn tenant_ownership(&self) -> TenantOwnership {
        TenantOwnership::Undeclared
    }

    fn tenant_condition(&self) -> Option<laravel::db::Condition> {
        None
    }

    fn requires_tenant_subscription(&self) -> Option<bool> {
        None
    }
}

fn main() {}
