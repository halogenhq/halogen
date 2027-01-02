<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Catalog;

use Halogen\Attributes\Slug;
use Halogen\CustomPage;

#[Slug('catalog/new')]
final class ProposalPage extends CustomPage
{
    public function ability(): string
    {
        return 'open-admin';
    }

    public function component(): string
    {
        return 'Proposal';
    }
}
