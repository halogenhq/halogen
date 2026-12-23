<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Studio\Faulty;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\FormState;
use Halogen\Form\TextInput;
use Halogen\Page;
use Halogen\Tests\Fixtures\Studio\Shout;

/** @extends Page<ReleaseData> */
final class NotesPage extends Page
{
    protected string $data = ReleaseData::class;

    public function ability(): string
    {
        return 'open-admin';
    }

    public function form(Columns $release): Form
    {
        return Form::make([TextInput::make($release->notes)->hintAction(Shout::class)->afterStateUpdated(fn (FormState $state) => null)]);
    }
}
