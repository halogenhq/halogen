<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Studio;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\HasNavigationBadge;
use Halogen\Resource;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Schema\NavigationBadge;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Models\Post;

/** @extends \Halogen\Resource<Post> */
final class StoryResource extends Resource implements HasNavigationBadge
{
    protected string $model = Post::class;

    public function slug(): string
    {
        return 'stories';
    }

    public function navigationGroup(): string
    {
        return 'Newsroom';
    }

    public function navigationIcon(): Icon
    {
        return Icon::FileText;
    }

    public function navigationActiveIcon(): Icon
    {
        return Icon::File;
    }

    public function navigationBadge(): ?NavigationBadge
    {
        $count = Post::query()->count();

        return $count === 0 ? null : new NavigationBadge((string) $count, Color::Warning);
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
