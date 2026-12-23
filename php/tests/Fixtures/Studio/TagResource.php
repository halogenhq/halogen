<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Studio;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\HasNavigationBadge;
use Halogen\Resource;
use Halogen\Schema\NavigationBadge;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Models\Post;

/** @extends \Halogen\Resource<Post> */
final class TagResource extends Resource implements HasNavigationBadge
{
    protected string $model = Post::class;

    public function slug(): string
    {
        return 'tags';
    }

    public function navigationLabel(): string
    {
        return 'Tags';
    }

    public function cluster(): string
    {
        return SiteCluster::class;
    }

    public function navigationBadge(): NavigationBadge
    {
        return new NavigationBadge('3');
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
