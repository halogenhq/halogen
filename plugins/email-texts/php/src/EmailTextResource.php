<?php

declare(strict_types=1);

namespace Halogen\EmailTexts;

use Halogen\Action\EditAction;
use Halogen\Action\Page;
use Halogen\Cluster;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\CustomEntry;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Form\Form;
use Halogen\Form\RichEditor;
use Halogen\Form\Section;
use Halogen\Form\TextInput;
use Halogen\HasNavigationBadge;
use Halogen\Resource;
use Halogen\Schema\Absent;
use Halogen\Schema\Color;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Schema\NavigationBadge;
use Halogen\Schema\PageHeading;
use Halogen\Schema\RichEditorTool as Tool;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Mail\Mailable;

/**
 * The page of an email's texts, in a panel that has the plugin:
 *
 *     final class OrderShippedTextResource extends EmailTextResource
 *     {
 *         protected string $email = OrderShipped::class;
 *     }
 *
 * @extends \Halogen\Resource<LanguageText>
 */
abstract class EmailTextResource extends Resource implements HasNavigationBadge
{
    protected string $model = LanguageText::class;

    /** @var class-string<Mailable&HasEmailText> */
    protected string $email;

    public function __construct(private readonly EmailTexts $plugin, private readonly Preview $preview) {}

    /** @internal */
    public function recordStore(): LanguageTexts
    {
        return app(LanguageTexts::class, ['email' => $this->email, 'plugin' => $this->plugin]);
    }

    public function slug(): string
    {
        return $this->declared()->name;
    }

    public function modelLabel(): string
    {
        return __('email text');
    }

    public function pluralModelLabel(): string
    {
        return __('email texts');
    }

    public function navigationLabel(): string
    {
        return $this->declared()->label;
    }

    public function navigationIcon(): Icon|CustomIcon
    {
        return parent::navigationIcon() ?? Icon::Mail;
    }

    public function navigationGroup(): ?string
    {
        return $this->plugin->navigationGroup;
    }

    /** @return class-string<Cluster>|null */
    public function cluster(): ?string
    {
        return $this->plugin->cluster ?? ($this->plugin->navigationGroup === null ? EmailTextsCluster::class : null);
    }

    public function navigationBadge(): ?NavigationBadge
    {
        $count = $this->recordStore()->needingAttention();

        return $count === 0 ? null : new NavigationBadge((string) $count, Color::Danger, __('Texts that aren\'t sent'));
    }

    public function recordTitle(Columns $text): Column
    {
        return $text->language;
    }

    public function hasCreatePage(): bool
    {
        return false;
    }

    public function pageHeading(Page $page): PageHeading
    {
        return new PageHeading(subheading: $this->declared()->description ?? Absent::Property, title: $this->declared()->label);
    }

    public function recordHeading(Page $page, Model $record): ?PageHeading
    {
        $line = $record->notice ?? $this->declared()->description;

        return $line === null ? null : new PageHeading(subheading: $line);
    }

    public function form(Columns $text): Form
    {
        $email = $this->declared();

        return Form::make([
            TextInput::make($text->subject)->label(__('Subject'))->mergeTags($email->subjectTags())->required()->maxLength(255)->columnSpanFull(),
            RichEditor::make($text->body)->label(__('Body'))->mergeTags($email->tags)
                ->toolbarButtons([
                    [Tool::Bold, Tool::Italic, Tool::Underline, Tool::Link],
                    [Tool::H2, Tool::H3],
                    [Tool::BulletList, Tool::OrderedList, Tool::Blockquote, Tool::HorizontalRule],
                    [Tool::MergeTags],
                    [Tool::Undo, Tool::Redo],
                ])
                ->required()
                ->columnSpanFull(),
            $this->preview(),
            Section::make(__('Default text'))
                ->description(__('What goes out while this language has no text of yours.'))
                ->schema([
                    TextEntry::computed('default_subject', fn (LanguageText $one): string => $one->default_subject)->label(__('Subject')),
                    TextEntry::computed('default_body', fn (LanguageText $one): string => $one->default_body)->label(__('Body'))->html(),
                ])
                ->columns(1)
                ->collapsed()
                ->columnSpanFull(),
        ]);
    }

    public function table(Columns $text): Table
    {
        return Table::make([
            TextColumn::make($text->language)->label(__('Language')),
            TextColumn::make($text->subject)->label(__('Subject'))->wrap(),
            TextColumn::enum($text->state)->label(__('Text'))->badge(),
            TextColumn::make($text->updated_at)->label(__('Changed'))->since()->placeholder('–'),
        ])
            ->recordActions([EditAction::make(), ResetText::class])
            ->withoutPagination();
    }

    public function infolist(Columns $text): Infolist
    {
        return Infolist::make([
            TextEntry::enum($text->state)->label(__('Text'))->badge(),
            TextEntry::make($text->updated_at)->label(__('Changed'))->since()->placeholder('–'),
            $this->preview(),
        ]);
    }

    public function viewHeaderActions(Columns $text): array
    {
        return [EditAction::make(), SendTest::class, ResetText::class];
    }

    public function editHeaderActions(Columns $text): array
    {
        return [SendTest::class, ResetText::class];
    }

    private function preview(): CustomEntry
    {
        return CustomEntry::computed('preview', EmailTexts::PREVIEW, fn (LanguageText $text): array => $this->preview->of($text))
            ->label(__('Preview'))
            ->props(Preview::props())
            ->columnSpanFull();
    }

    private function declared(): EmailText
    {
        return EmailText::of($this->email);
    }
}
