<?php

declare(strict_types=1);

namespace Halogen\Webhooks;

use Illuminate\Database\Eloquent\Model;

/** An event of a panel with tenants. */
interface SendsTenantWebhook extends SendsWebhook
{
    /** The tenant whose webhooks receive it. */
    public function webhookTenant(): Model;
}
