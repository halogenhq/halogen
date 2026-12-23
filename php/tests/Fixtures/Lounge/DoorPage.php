<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Lounge;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Page;

/** @extends Page<DoorData> */
final class DoorPage extends Page
{
    protected string $data = DoorData::class;

    public function ability(): string
    {
        return 'open-lounge';
    }

    public function headerActions(): array
    {
        return [Greet::class];
    }

    public function form(Columns $columns): Form
    {
        return Form::make([]);
    }
}
