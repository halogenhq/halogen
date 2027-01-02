<?php

declare(strict_types=1);

namespace App\Admin\Pages;

use App\Admin\Actions\SharePreview;
use App\Models\Post;
use Halogen\Action\EditAction;
use Halogen\Attributes\Navigation;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Text;
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;
use Halogen\RecordPage;
use Halogen\Schema\Icon;

/**
 * What a reader sees of the post in search results, which the editors check before it goes out. The edit page changes it.
 *
 * @extends RecordPage<Post, SearchListing>
 */
#[Navigation(icon: Icon::Search)]
final class SeoPreviewPage extends RecordPage
{
    protected string $data = SearchListing::class;

    public function title(): string
    {
        return __('SEO preview');
    }

    public function headerActions(): array
    {
        return [EditAction::make(), SharePreview::class];
    }

    public function form(Columns $listing): Form
    {
        return Form::make([
            Text::make(__('Engines cut a title after about 60 characters and a description after about 160')),
            TextInput::make($listing->title)->maxLength(60),
            TextInput::make($listing->slug)->prefix('/'),
            Textarea::make($listing->description)->nullable()->maxLength(160)->autosize(),
            TextInput::make($listing->canonical_url)->label(__('Canonical URL'))->nullable()->url(),
        ]);
    }

    public function mount(Post $post): SearchListing
    {
        return new SearchListing($post->seo_title ?? $post->title, $post->slug, $post->excerpt, $post->canonical_url);
    }
}
