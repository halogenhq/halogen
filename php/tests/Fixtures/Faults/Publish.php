<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Faults;

use Halogen\Action\Action;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Tests\Fixtures\Desk\Assign;
use Halogen\Tests\Fixtures\Desk\PublishInput;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Tests\Fixtures\Models\User;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Post, PublishInput> */
final class Publish extends Action
{
    protected string $model = Post::class;

    public function ability(): string
    {
        return 'publish';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->schema(PublishInput::class, fn (Columns $input): array => [
                TextInput::make($input->titel),
                Toggle::make($input->title),
            ])
            ->visibleUsing(fn (User $user): bool => true)
            ->extraFooterAction(Assign::class);
    }

    public function handle(Model $record, Input $input): null
    {
        $record->titel = $input->titel;

        return null;
    }
}
