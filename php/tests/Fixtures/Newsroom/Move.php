<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Newsroom;

use Halogen\Action\Action;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Article, MoveInput> */
final class Move extends Action
{
    protected string $model = Article::class;

    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->schema(MoveInput::class, fn (Columns $input, Columns $article): array => [
            Select::relationship($article->issue->title),
            TextInput::make($input->number),
        ]);
    }

    public function handle(Model $record, Input $input): null
    {
        $record->update(['issue_id' => $input->issue_id ?? $input->number]);

        return null;
    }
}
