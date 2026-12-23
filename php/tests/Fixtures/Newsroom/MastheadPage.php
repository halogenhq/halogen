<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Newsroom;

use Halogen\CustomPage;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Http\Request;

final class MastheadPage extends CustomPage
{
    public function __construct(private readonly CurrentTenant $tenant) {}

    public function ability(): string
    {
        return 'open-admin';
    }

    public function cluster(): string
    {
        return PressCluster::class;
    }

    public function component(): string
    {
        return 'Masthead';
    }

    public function props(Request $request): array
    {
        return ['tenant' => $this->tenant->get()?->tenantName(), 'url' => self::url()];
    }
}
