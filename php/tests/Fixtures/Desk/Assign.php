<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Desk;

use Halogen\Action\Action;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Tests\Fixtures\Models\Post;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Post, AssignInput> */
final class Assign extends Action
{
    protected string $model = Post::class;

    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->label('Hand over')
            ->slideOver()
            ->authorizationNotification()
            ->authorizationMessage('Ask the desk.')
            ->schema(AssignInput::class, fn (Columns $input, Columns $post): array => [
                Select::relationship($post->author->name)->required(),
                TextInput::make($input->token)->password()->required(),
                TextInput::make($input->fee)->visibleFor('feature'),
            ]);
    }

    /** @var list<AssignInput> */
    public static array $seen = [];

    public function handle(Model $record, Input $input): null
    {
        self::$seen[] = $input;
        $record->forceFill(['author_id' => $input->author_id, 'fee' => $input->fee ?? $record->fee])->save();

        return null;
    }
}
