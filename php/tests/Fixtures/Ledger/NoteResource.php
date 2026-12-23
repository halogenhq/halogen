<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Ledger;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Models\Post;

/**
 * The posts, of which nothing is logged.
 *
 * @extends \Halogen\Resource<Post>
 */
final class NoteResource extends Resource
{
    protected string $model = Post::class;

    public function slug(): string
    {
        return 'notes';
    }

    public function hasActivityLog(): bool
    {
        return false;
    }

    public function form(Columns $post): Form
    {
        return Form::make([TextInput::make($post->title)]);
    }

    public function table(Columns $post): Table
    {
        return Table::make([TextColumn::make($post->title)]);
    }
}
