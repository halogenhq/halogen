<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Desk;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\FooterAction;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\DateTimePicker;
use Halogen\Form\TextInput;
use Halogen\Tests\Fixtures\Models\Post;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Carbon;

/** @extends Action<Post, PublishInput> */
final class Schedule extends Action implements FooterAction
{
    protected string $model = Post::class;

    public function ability(): string
    {
        return 'publish';
    }

    public function definition(Definition $action): Definition
    {
        return $action->schema(PublishInput::class, fn (Columns $input): array => [
            DateTimePicker::make($input->published_at)->required(),
            TextInput::make($input->title)->required(),
        ]);
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        $record->forceFill(['published_at' => $input->published_at])->save();

        return ActionResult::success('Scheduled.');
    }

    public function fillFrom(Model $record, Input $parent): PublishInput
    {
        assert($parent instanceof PublishInput);

        return new PublishInput(Carbon::parse('2030-01-01 09:00', 'UTC'), "{$parent->title} (soon)");
    }
}
