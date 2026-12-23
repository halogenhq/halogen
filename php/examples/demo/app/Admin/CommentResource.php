<?php

declare(strict_types=1);

namespace App\Admin;

use App\Admin\Actions\Approve;
use App\Admin\Actions\ApproveSelected;
use App\Admin\Actions\MarkAsSpam;
use App\Admin\Actions\MarkSelectedAsSpam;
use App\Enums\CommentStatus;
use App\Models\Comment;
use App\Models\Post;
use Halogen\Action\ActionGroup;
use Halogen\Action\Definition;
use Halogen\Action\DeleteAction;
use Halogen\Action\DeleteBulkAction;
use Halogen\Action\EditAction;
use Halogen\Action\ForceDeleteAction;
use Halogen\Action\ForceDeleteBulkAction;
use Halogen\Action\RestoreAction;
use Halogen\Action\RestoreBulkAction;
use Halogen\Action\UrlAction;
use Halogen\Action\ViewAction;
use Halogen\Ai\AiAccess;
use Halogen\Api\ApiAccess;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Form\Form;
use Halogen\Form\MarkdownEditor;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\HasNavigationBadge;
use Halogen\Resource;
use Halogen\Schema\Color;
use Halogen\Schema\ContainerSize;
use Halogen\Schema\Icon;
use Halogen\Schema\MarkdownEditorTool;
use Halogen\Schema\NavigationBadge;
use Halogen\Schema\RecordActionsPosition;
use Halogen\Schema\RecordClick;
use Halogen\Schema\TableDensity;
use Halogen\Table\Count;
use Halogen\Table\DateFilter;
use Halogen\Table\Group;
use Halogen\Table\SelectColumn;
use Halogen\Table\SelectFilter;
use Halogen\Table\Tab;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Table\TrashedFilter;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use SortDirection;

/** @extends \Halogen\Resource<Comment> */
final class CommentResource extends Resource implements HasNavigationBadge
{
    protected string $model = Comment::class;

    public function recordTitle(Columns $comment): Column
    {
        return $comment->author_name;
    }

    /** "Comment by Ada on Rust in the kernel": a reader's name alone doesn't tell one comment from another. */
    public function recordTitleUsing(Model $comment): string
    {
        return $comment->post === null
            ? $comment->author_name
            : __('Comment by :author on :post', ['author' => $comment->author_name, 'post' => $comment->post->title]);
    }

    public function query(Builder $query): Builder
    {
        return $query->with('post');
    }

    public function version(Columns $comment): Column
    {
        return $comment->lock_version;
    }

    public function tenantOwnershipRelationship(Columns $comment): Relation
    {
        return $comment->post;
    }

    public function navigationGroup(): string
    {
        return Desk::Newsroom->value;
    }

    public function navigationIcon(): Icon
    {
        return Icon::MessageSquare;
    }

    public function navigationSort(): int
    {
        return 2;
    }

    public function navigationBadge(): ?NavigationBadge
    {
        $waiting = $this->scopedQuery()->where('status', CommentStatus::Pending)->count();

        return $waiting === 0 ? null : new NavigationBadge((string) $waiting, Color::Warning);
    }

    /** A moderator clears the pending queue with an AI client. A reader's email stays with the moderators. */
    public function ai(Columns $comment): AiAccess
    {
        return AiAccess::read()
            ->update()
            ->delete()
            ->bulkAction(ApproveSelected::class)
            ->bulkAction(MarkSelectedAsSpam::class)
            ->bulkAction(DeleteBulkAction::class)
            ->withoutFields([$comment->author_email]);
    }

    /** A moderator's script sweeps the queue every hour. */
    public function api(Columns $comment): ApiAccess
    {
        return ApiAccess::read()->bulkAction(ApproveSelected::class)->bulkAction(MarkSelectedAsSpam::class);
    }

    public function form(Columns $comment): Form
    {
        return Form::make([
            Select::relationship($comment->post->title)->label(__('Post'))->searchable()->tableSelect()->required(),
            TextInput::make($comment->author_name)->required()->maxLength(255),
            TextInput::make($comment->author_email)->email()->required(),
            MarkdownEditor::make($comment->body)
                ->required()
                ->maxLength(10_000)
                ->toolbarButtons([
                    [MarkdownEditorTool::Bold, MarkdownEditorTool::Italic, MarkdownEditorTool::Link],
                    [MarkdownEditorTool::Blockquote, MarkdownEditorTool::CodeBlock, MarkdownEditorTool::BulletList, MarkdownEditorTool::OrderedList],
                    [MarkdownEditorTool::AttachFiles],
                    [MarkdownEditorTool::Undo, MarkdownEditorTool::Redo],
                ])
                ->fileAttachmentsDisk('public')
                ->fileAttachmentsDirectory('comments')
                ->maxHeight('32rem')
                ->columnSpanFull(),
            Select::enum($comment->status)->required(),
            TextInput::make($comment->ip_address)->label(__('IP address'))->ip()->nullable()->readOnly(),
        ]);
    }

    public function table(Columns $comment): Table
    {
        return Table::make([
            TextColumn::make($comment->author_name)->label(__('Author'))->searchable()->description($comment->author_email)->cardTitle(),
            TextColumn::make($comment->body)->searchable()->markdown()->lineClamp(2)->grow()->cardDescription()->summarize(Count::make()->label(__('Comments'))),
            // What the comment answers, whose headline, stage and writer open beside it before a moderator approves it.
            TextColumn::relationship($comment->post->title)
                ->label(__('Post'))
                ->limit(40)
                ->peekUsing(Post::class, fn (Columns $post): array => [$post->title, $post->stage, $post->user->name])
                ->cardMeta(),
            SelectColumn::enum($comment->status)->width('8rem')->cardMeta(),
            // The groups name the day already, so a narrow list leaves the room to the comment.
            TextColumn::make($comment->created_at)->label(__('Received'))->since()->dateTooltip()->sortable()->visibleFrom(ContainerSize::FiveXl)->cardMeta(),
        ])->filters([
            SelectFilter::relationship($comment->post->title)->label(__('Post'))->searchable()->promoted(),
            DateFilter::make($comment->created_at)->label(__('Received'))->time(),
            // Where an editor finds a comment that a moderator deleted by mistake.
            TrashedFilter::make()->label(__('Deleted comments')),
        ])->tabs([
            Tab::make('pending')
                ->label(__('Pending'))
                ->icon(Icon::Clock)
                ->filter($comment->status, CommentStatus::Pending)
                ->badgeCount()
                ->badgeColor(Color::Warning),
            Tab::make('approved')->label(__('Approved'))->icon(Icon::Check)->filter($comment->status, CommentStatus::Approved),
            Tab::make('spam')
                ->label(__('Spam'))
                ->icon(Icon::ShieldX)
                ->filter($comment->status, CommentStatus::Spam)
                ->badgeCount()
                ->badgeColor(Color::Danger),
        ])
            ->defaultSort($comment->created_at, SortDirection::Descending)
            // The queue by the day that each comment came in, with how many of them the tab holds.
            ->groups([Group::date($comment->created_at)->label(__('Received'))->descending()])
            ->defaultGroup($comment->created_at)
            ->emptyStateHeading(__('No comments yet'))
            ->emptyStateDescription(__('Comments show here once a reader writes one.'))
            ->emptyStateIcon(Icon::MessageSquare)
            ->poll(30)
            ->pollingToggle()
            ->infiniteScroll()
            ->withoutSplitSearchTerms()
            ->maxSelectableRecords(500)
            ->recordClick(RecordClick::Select)
            ->expand(Infolist::make([TextEntry::make($comment->body)->label(__('Comment'))]))
            ->expandSingle()
            ->density(TableDensity::Comfortable)
            ->recordColorUsing(fn (Comment $comment): ?Color => $comment->status === CommentStatus::Spam ? Color::Danger : null)
            ->recordActionsPosition(RecordActionsPosition::BeforeColumns)
            ->recordActions([
                // Beside each comment's menu, as a moderator clears the queue one after the other.
                Approve::using(fn (Definition $action): Definition => $action->iconButton()),
                MarkAsSpam::class,
                ActionGroup::make([EditAction::make(), DeleteAction::make(), RestoreAction::make(), ForceDeleteAction::make()]),
            ])
            ->toolbarActions([ActionGroup::make([ApproveSelected::class, MarkSelectedAsSpam::class, DeleteBulkAction::make(), RestoreBulkAction::make(), ForceDeleteBulkAction::make()])]);
    }

    /** A moderator who searched the list or left its first tab gets back to the queue. */
    public function indexHeaderActions(): array
    {
        return [
            UrlAction::make('Pending')->label(__('Pending'))->url('?tab=pending')->visibleFor('create')->countBadgeUsing($this->navigationBadge(...)),
        ];
    }

    public function editHeaderActions(Columns $comment): array
    {
        return [
            Approve::class,
            MarkAsSpam::class,
            ViewAction::make(),
            DeleteAction::make(),
        ];
    }
}
