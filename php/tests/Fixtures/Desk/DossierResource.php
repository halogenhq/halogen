<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Desk;

use Halogen\Action\ClientAction;
use Halogen\Action\UrlAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\IconEntry;
use Halogen\Entries\Infolist;
use Halogen\Entries\RepeatableEntry;
use Halogen\Entries\TextEntry;
use Halogen\Form\Callout;
use Halogen\Form\Form;
use Halogen\Form\Group;
use Halogen\Form\Section;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Models\Comment;
use Halogen\Tests\Fixtures\Models\Post;

use function Halogen\Form\field;

/**
 * The posts as their desk reads them, whose View page is an infolist.
 *
 * @extends \Halogen\Resource<Post>
 */
final class DossierResource extends Resource
{
    protected string $model = Post::class;

    public function slug(): string
    {
        return 'dossiers';
    }

    public function recordTitle(Columns $post): Column
    {
        return $post->title;
    }

    public function form(Columns $post): Form
    {
        return Form::make([
            TextInput::make($post->title)->required(),
            TextInput::make($post->fee)->visibleFor('viewFee')->suffixAction(RoundFee::class)->suffixAction(QuoteFee::class)->hintAction(ClientAction::copy('Copy fee', $post->fee)),
            TextEntry::make($post->fee)->label('Fee, as paid')->money('USD'),
            TextEntry::make($post->status)->urlUsing(fn (Post $post): string => "/desk/stories/{$post->id}"),
        ]);
    }

    public function infolist(Columns $post): Infolist
    {
        return Infolist::make([
            Callout::make('Nobody featured it')->hiddenWhen(field($post->featured)->isTrue()),
            Section::make('Publishing')
                ->headerActions([Publish::class, UrlAction::make('Read')->urlUsing(fn (Post $post): ?string => $post->featured ? null : "/blog/{$post->id}")])
                ->schema([
                    TextEntry::make($post->status)->badge()->urlUsing(fn (Post $post): string => $post->featured ? 'javascript:alert(1)' : "/blog/{$post->id}")->suffixAction(Publish::class),
                    TextEntry::make($post->fee)->visibleFor('viewFee'),
                    IconEntry::boolean($post->featured)->visibleUsing(fn (Post $post): bool => $post->featured),
                ]),
            Group::make()->visibleFor('viewFee')->schema([TextEntry::computed('margin', fn (Post $post): float => (float) $post->fee / 2)]),
            TextEntry::relationship($post->author->name),
            Section::make('Discussion')->lazy()->schema([
                TextEntry::count($post->comments),
                RepeatableEntry::relationship($post->comments)->maxItemsForProcessing(2)->schema(Comment::class, fn (Columns $comment): array => [
                    TextEntry::make($comment->body)->visibleUsing(fn (Comment $comment): bool => $comment->body !== 'Spam'),
                    TextEntry::computed('length', fn (Comment $comment): int => strlen($comment->body))->visibleFor('viewFee'),
                ]),
            ]),
            RepeatableEntry::make($post->settings)->schema(VisitInput::class, fn (Columns $link): array => [
                TextEntry::make($link->url)->icon(Icon::Link)->urlUsing(fn (VisitInput $link): string => $link->url),
            ]),
        ]);
    }

    public function table(Columns $post): Table
    {
        return Table::make([TextColumn::make($post->title)])->recordActions([Publish::class, Settle::class])->toolbarActions([]);
    }

    public function viewHeaderActions(Columns $post): array
    {
        return [];
    }
}
