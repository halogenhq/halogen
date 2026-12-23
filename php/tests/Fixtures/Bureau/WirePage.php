<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Bureau;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Page;

/** @extends Page<Wire> */
final class WirePage extends Page
{
    protected string $data = Wire::class;

    public function ability(): string
    {
        return 'read-wire';
    }

    public function moderateDiscussionAbility(): string
    {
        return 'moderate-wire';
    }

    public function hasDiscussions(): bool
    {
        return true;
    }

    public function form(Columns $wire): Form
    {
        return Form::make([TextInput::make($wire->source)]);
    }
}
