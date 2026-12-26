<?php

declare(strict_types=1);

namespace Tests;

use Halogen\Action\NoInput;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Page;

/** @extends Page<NoInput> */
final class StocktakingPage extends Page
{
    protected string $data = NoInput::class;

    public function ability(): string
    {
        return 'open-admin';
    }

    public function form(Columns $input): Form
    {
        return Form::make([]);
    }
}
