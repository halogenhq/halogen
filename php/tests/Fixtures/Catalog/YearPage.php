<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Catalog;

use Halogen\Attributes\Slug;
use Halogen\CustomPage;

#[Slug('years/{year}')]
final class YearPage extends CustomPage
{
    public function ability(): string
    {
        return 'open-admin';
    }

    public function component(): string
    {
        return 'Year';
    }

    public function cluster(): string
    {
        return ArchiveCluster::class;
    }
}
