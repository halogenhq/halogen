<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Newsroom;

use Halogen\Action\BulkAction;
use Halogen\Action\Definition;
use Halogen\Eloquent\Columns;
use Halogen\Form\Select;
use Halogen\Form\TextInput;

/** @extends BulkAction<Article, MoveInput> */
final class MoveSelected extends BulkAction
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->schema(MoveInput::class, fn (Columns $input, Columns $article): array => [
            Select::relationship($article->issue->title)->createOptionForm()->editOptionForm(),
            TextInput::make($input->number),
        ]);
    }

    public function handle(Article $record, MoveInput $input): void
    {
        $record->update(['issue_id' => $input->issue_id ?? $input->number]);
    }
}
