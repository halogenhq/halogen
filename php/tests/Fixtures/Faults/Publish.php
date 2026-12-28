<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Faults;

use Halogen\Action\Action;
use Halogen\Action\Definition;
use Halogen\Eloquent\Columns;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Tests\Fixtures\Desk\Assign;
use Halogen\Tests\Fixtures\Desk\PublishInput;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Tests\Fixtures\Models\User;

/** @extends Action<Post, PublishInput> */
final class Publish extends Action
{
    public function ability(): string
    {
        return 'publish';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->schema(PublishInput::class, fn (Columns $input): array => [
                TextInput::make($input->titel), // @phpstan-ignore property.notFound
                Toggle::make($input->title), // @phpstan-ignore argument.type
            ])
            ->visibleUsing(fn (User $user): bool => true) // @phpstan-ignore argument.type
            ->extraFooterAction(Assign::class); // @phpstan-ignore argument.type
    }

    public function handle(Post $record, PublishInput $input): null
    {
        $record->titel = $input->titel; // @phpstan-ignore property.notFound, property.notFound

        return null;
    }
}
