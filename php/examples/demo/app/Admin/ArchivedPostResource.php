<?php

declare(strict_types=1);

namespace App\Admin;

use App\Models\Post;
use Halogen\Action\Page;
use Halogen\Ai\AiAccess;
use Halogen\Eloquent\Columns;
use Halogen\Imports\Importer;
use Halogen\Schema\Icon;
use Halogen\Schema\PageHeading;
use Halogen\Table\Table;
use Illuminate\Database\Eloquent\Builder;

/** The posts published more than 90 days ago, which editors go back to for corrections and search updates. */
final class ArchivedPostResource extends PostResource
{
    protected string $model = Post::class;

    public function slug(): string
    {
        return 'archived-posts';
    }

    public function pluralModelLabel(): string
    {
        return __('archived posts');
    }

    public function navigationLabel(): string
    {
        return __('Archived posts');
    }

    public function navigationIcon(): Icon
    {
        return Icon::Archive;
    }

    /** A post starts on the whole shelf, from a file too. */
    public function hasCreatePage(): bool
    {
        return false;
    }

    public function import(Columns $post): ?Importer
    {
        return null;
    }

    public function pageHeading(Page $page): ?PageHeading
    {
        return $page === Page::Index ? new PageHeading(subheading: __('Published more than 90 days ago')) : null;
    }

    public function query(Builder $query): Builder
    {
        return parent::query($query)->where('published', true)->where('published_at', '<', now()->subDays(90));
    }

    public function ai(Columns $post): AiAccess
    {
        return AiAccess::read()->withoutFields([$post->fee]);
    }

    /** No tab matches a post this old, and the partners' feed adds new posts. */
    public function table(Columns $post): Table
    {
        return parent::table($post)->tabs([])->emptyStateActions();
    }

    public function indexHeaderActions(): array
    {
        return [];
    }
}
