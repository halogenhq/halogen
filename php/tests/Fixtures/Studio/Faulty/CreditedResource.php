<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Studio\Faulty;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Navigation\SubNavigationPage;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Models\Post;

/** @extends \Halogen\Resource<Post> */
final class CreditedResource extends Resource
{
    protected string $model = Post::class;

    public function form(Columns $post): Form
    {
        return Form::make([TextInput::make($post->title)]);
    }

    public function table(Columns $post): Table
    {
        return Table::make([TextColumn::make($post->title)]);
    }

    public function recordSubNavigation(): array
    {
        return [SubNavigationPage::view(), SubNavigationPage::edit(), SubNavigationPage::page(CreditsPage::class)];
    }
}
