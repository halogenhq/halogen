<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Desk;

use Halogen\Action\Action;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\DateTimePicker;
use Halogen\Form\FormState;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Tests\Fixtures\Models\Status;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Post, SignInput> */
final class Sign extends Action
{
    protected string $model = Post::class;

    /** @var list<SignInput> */
    public static array $seen = [];

    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->schema(SignInput::class, fn (Columns $input, Columns $post): array => [
            TextInput::make($input->title)->required()->maxLength(20)->uniqueIn($post->title)
                ->afterStateUpdated(fn (FormState $state) => $state
                    ->set($input->note, "{$state->get($input->status)?->name}: {$state->get($input->title)}")
                    ->set($input->status, Status::Published)
                    ->set($input->due, now()->setDate(2026, 3, 1)->startOfDay())
                    ->set($post->author_id, 1)),
            TextInput::make($input->note)->withoutTrim()->different($input->title),
            Select::enum($input->status)->nullable(),
            DateTimePicker::make($input->due),
            Select::relationship($post->author->name)->editableFor('feature'),
            TextInput::make($input->input('current_password'))->password()->currentPassword()->required(),
        ]);
    }

    public function handle(Model $record, Input $input): null
    {
        self::$seen[] = $input;
        $record->forceFill(['title' => $input->title])->save();

        return null;
    }
}
