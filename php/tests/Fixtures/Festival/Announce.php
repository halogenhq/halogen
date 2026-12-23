<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Festival;

use Halogen\Action\Action;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\FileUpload;
use Halogen\Form\FormState;
use Halogen\Form\Repeater;
use Halogen\Form\TextInput;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Festival, AnnounceInput> */
final class Announce extends Action
{
    protected string $model = Festival::class;

    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->schema(AnnounceInput::class, fn (Columns $input): array => [
            Repeater::make($input->lineup, Speaker::class, fn (Columns $speaker): array => [
                TextInput::make($speaker->name)->required()->afterStateUpdated(fn (FormState $state): FormState => $state->set($speaker->topic, "{$state->get($speaker->name)}'s talk")),
                TextInput::make($speaker->topic),
                FileUpload::make($speaker->photo)->disk('local')->directory('speakers')->image(),
            ])->minItems(1),
        ]);
    }

    public function handle(Model $record, Input $input): null
    {
        $record->update(['speakers' => [...$record->speakers, ...$input->lineup]]);

        return null;
    }
}
