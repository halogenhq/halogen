<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Agenda;

use Halogen\Action\Definition;
use Halogen\Action\FormAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\FormState;
use Halogen\Form\Repeater;
use Halogen\Form\Section;
use Halogen\Form\TextInput;
use Halogen\Tests\Fixtures\Festival\AnnounceInput;
use Halogen\Tests\Fixtures\Festival\Speaker;

/** @extends FormAction<Talk, AnnounceInput> */
final class InviteSpeakers extends FormAction
{
    public function definition(Definition $action): Definition
    {
        return $action->schema(AnnounceInput::class, fn (Columns $input): array => [
            Repeater::make($input->lineup, Speaker::class, fn (Columns $speaker): array => [
                Section::make('Contact')->visibleFor('pay')->schema([TextInput::make($speaker->email)]),
            ]),
        ]);
    }

    public function handle(FormState $state): null
    {
        return null;
    }
}
