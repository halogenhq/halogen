<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Catalog;

use Halogen\Attributes\Slug;
use Halogen\CustomPage;
use Illuminate\Http\Request;

#[Slug('terms/{year}/{term}')]
final class TermPage extends CustomPage
{
    public function ability(): string
    {
        return 'open-admin';
    }

    public function component(): string
    {
        return 'Term';
    }

    public function where(): array
    {
        return ['year' => '[0-9]{4}'];
    }

    public function props(Request $request): array
    {
        return ['at' => [$request->route('year'), $request->route('term')]];
    }
}
