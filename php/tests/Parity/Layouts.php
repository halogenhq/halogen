<?php

declare(strict_types=1);

namespace Halogen\Tests\Parity;

use Halogen\Action\SaveSectionAction;
use Halogen\Eloquent\Columns;
use Halogen\Entries\TextEntry;
use Halogen\Form\Callout;
use Halogen\Form\DateTimePicker;
use Halogen\Form\EmptyState;
use Halogen\Form\Fieldset;
use Halogen\Form\Flex;
use Halogen\Form\Form;
use Halogen\Form\FusedGroup;
use Halogen\Form\Grid;
use Halogen\Form\Group;
use Halogen\Form\Icon as IconComponent;
use Halogen\Form\Image;
use Halogen\Form\Markdown;
use Halogen\Form\Section;
use Halogen\Form\Slot;
use Halogen\Form\Step;
use Halogen\Form\Tab;
use Halogen\Form\Tabs;
use Halogen\Form\TagsInput;
use Halogen\Form\Text;
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Form\UnorderedList;
use Halogen\Form\Wizard;
use Halogen\Schema\Color;
use Halogen\Schema\ContainerSize;
use Halogen\Schema\Icon;
use Halogen\Schema\Status;
use Halogen\Schema\Width;
use Halogen\Tests\Parity\Actions\CheckLinks;
use Halogen\Tests\Parity\Actions\ShortenTitle;

use function Halogen\Form\field;

/** The layouts of the corpus, by the case that each builds. */
final class Layouts
{
    /** @return array<string, list<Form>> */
    public static function forms(): array
    {
        $post = new Columns(Post::class);
        $user = new Columns(User::class);

        return [
            'conditions' => [
                Form::make([
                    TextInput::make($post->title),
                    TextInput::make($post->reading_time)->nullable(),
                    TextInput::make($post->fee)->nullable(),
                    TagsInput::make($post->tags),
                    DateTimePicker::make($post->published_at),
                    Callout::make('A long read')->visibleWhen(field($post->reading_time)->gte(20)),
                    Callout::make('Free to read')->visibleWhen(field($post->fee)->lt(field($post->reading_time))),
                    TextInput::make($post->keywords)->nullable()->visibleWhen(field($post->title)->contains('Rust')->and(field($post->tags)->countGt(1))),
                    TextInput::make($post->slug)->visibleWhen(field($post->published_at)->gt('2026-01-01T00:00:00Z')),
                    Textarea::make($post->excerpt)->nullable()->visibleWhen(field($post->title)->startsWith('Learning')->or(field($post->content)->filled()->not())),
                ]),
            ],
            'field-presentation' => [
                0 => Form::make([
                    TextInput::make($post->title)->required()->liveValidation()
                        ->hint(Markdown::make('Starts with `https://`'))->hintColor(Color::Warning)->hintIcon(Icon::Info)->hintIconTooltip('Readers follow this link from feeds.')
                        ->helperText(Markdown::make('Read [the style guide](https://theforge.test/style).')),
                ]),
                1 => Form::make([
                    TextInput::make($post->slug)->required()->withoutRequiredMark()->afterLabel(Slot::text('Public')->prefixIcon(Icon::Globe)->color(Color::Info)),
                    TextInput::make($post->excerpt)->nullable()->maxLength(160)->belowContent(Slot::characterCount()),
                ]),
                2 => Form::make([
                    Section::make('Contact')->inlineLabel()->schema([TextInput::make($user->email)->email(), TextInput::make($user->phone)->tel()->nullable()]),
                    TextInput::make($user->website)->url()->nullable()->inlineLabel(),
                ]),
            ],
            'layout-options' => [
                Form::make([
                    Flex::make()->from(ContainerSize::FourXl)->schema([
                        Group::make()->schema([
                            TextInput::make($post->title),
                            FusedGroup::make('Slug and keywords')->columns(3)->schema([
                                TextInput::make($post->slug),
                                TextInput::make($post->keywords)->nullable()->columnSpan(2),
                            ]),
                        ]),
                        Group::make()->withoutGrow()->schema([
                            Section::make('Publishing')->icon(Icon::Eye)->compact()->headerActions([CheckLinks::class])->schema([Toggle::make($post->published)]),
                            Section::make('Search engines')->secondary()->collapsible()->persistCollapsed()->schema([TextInput::make($post->excerpt)->nullable()]),
                        ]),
                    ]),
                ]),
                Form::make([
                    Section::make('Money')->description('What the post costs.')->columns(2)->aside()->schema([
                        TextInput::make($post->fee)->nullable(),
                        TextInput::make($post->reading_time)->nullable(),
                    ]),
                ]),
                Form::make([
                    EmptyState::make('No sources yet')->description('Sources show here once the post cites some.')->icon(Icon::Inbox),
                    Text::make('Readers see a post once it is published.')->color(Color::Warning),
                    IconComponent::make(Icon::Lock)->label('Locked'),
                    Image::make('/storage/covers/rust.jpg', 'The cover')->width(320),
                    Image::decorative('/storage/rule.png'),
                    UnorderedList::make(['Pick the date', 'Check the cover']),
                    Callout::make('Links')->description('Check them before publishing.')->status(Status::Info)
                        ->controlActions([ShortenTitle::class])->footerActions([CheckLinks::class]),
                ]),
                Form::make([
                    Tabs::make([
                        Tab::make('Content')->badge('New')->badgeColor(Color::Success)->columns(2)->schema([TextInput::make($post->title), TextInput::make($post->slug)]),
                        Tab::make('Credits')->badgeCount($post->author)->schema([TextInput::make($post->keywords)->nullable()]),
                    ])->activeTab(2)->withoutContainer()->persistTab(),
                ]),
                Form::make([
                    Wizard::make([
                        Step::make('Draft')->columns(2)->schema([TextInput::make($post->title), TextInput::make($post->slug)]),
                        Step::make('Schedule')->schema([Toggle::make($post->published)]),
                        Step::make('Promote')->schema([Toggle::make($post->featured)]),
                    ])->skippable()->startOnStep(2)->submitLabel('Publish')->completedIcon(Icon::Check),
                ]),
                Form::make([
                    Section::make('Content')->schema([TextInput::make($post->title)]),
                    Section::make('Publishing')->schema([Toggle::make($post->published)]),
                ])->maxWidth(Width::FourXl)->tableOfContents(),
            ],
            'section-actions' => [
                Form::make([
                    Section::make('Search')->footerActions([SaveSectionAction::make()])->schema([TextInput::make($post->keywords)->nullable()]),
                ]),
            ],
            'form-layouts' => [
                Form::make([
                    Section::make('Publishing')->description('When readers see the post.')->schema([Toggle::make($post->published)]),
                    Section::make('Search')->collapsed()->schema([TextInput::make($post->keywords)->nullable()]),
                ]),
                Form::make([
                    Grid::make()->columns(3)->columnSpanFull()->schema([
                        TextInput::make($post->title),
                        TextInput::make($post->slug),
                        TextInput::make($post->keywords)->nullable(),
                    ]),
                    Group::make()->columns(2)->visibleWhen(field($post->published)->isTrue())->schema([
                        DateTimePicker::make($post->published_at),
                        DateTimePicker::make($post->embargo_on)->withoutTime(),
                    ]),
                ]),
                Form::make([
                    Fieldset::make('Contact')->schema([TextInput::make($user->email)->email(), TextInput::make($user->phone)->tel()->nullable()]),
                    Fieldset::make('Profile')->withoutBorder()->schema([TextInput::make($user->name)]),
                ]),
                Form::make([
                    Callout::make('Embargoed')->status(Status::Warning)->description("Don't share it before Monday."),
                    Callout::make('Published')->status(Status::Success),
                    Callout::make('Rejected')->status(Status::Danger),
                    Callout::make('Syndicated')->status(Status::Info)->description('Edit it at the source.'),
                    Callout::make('Sponsored')->icon(Icon::Megaphone)->color(Color::Primary)->visibleWhen(field($post->sponsored)->isTrue()),
                ]),
                Form::make([
                    Tabs::make([
                        Tab::make('Content')->icon(Icon::FileText)->schema([TextInput::make($post->title)]),
                        Tab::make('Search')->schema([TextInput::make($post->keywords)->nullable()]),
                    ]),
                    Tabs::make([Tab::make('Money')->schema([TextInput::make($post->fee)->nullable()])])->vertical(),
                ]),
                Form::make([
                    Tabs::make([
                        Tab::make('Content')->schema([TextInput::make($post->title)]),
                        Tab::make('Search')->schema([TextInput::make($post->keywords)->nullable()]),
                    ]),
                ]),
                Form::make([
                    Wizard::make([
                        Step::make('Draft')->description('What the post says.')->icon(Icon::Pencil)->schema([TextInput::make($post->title)->required()]),
                        Step::make('Publish')->schema([Toggle::make($post->published)]),
                    ]),
                ]),
                Form::make([
                    TextEntry::make($post->created_at)->label('Created')->dateTime(),
                    TextInput::make($post->title),
                ]),
                Form::make([
                    Toggle::make($post->published),
                    Section::make('Address')->disabledWhen(field($post->published)->isTrue())->schema([
                        TextInput::make($post->slug)->disabledWhen(field($post->keywords)->filled()),
                        TextInput::make($post->keywords)->nullable(),
                    ]),
                ]),
            ],
            'related-records' => [
                Form::make([
                    TextInput::make($post->title),
                    Group::belongsTo($post->author, fn (Columns $author): array => [
                        TextInput::make($author->name)->required(),
                        TextInput::make($author->email)->email(),
                        TextInput::make($author->phone)->nullable()->tel(),
                    ])->columns(2),
                ]),
                Form::make([
                    TextInput::make($post->title)->required(),
                    Fieldset::hasOne($post->talk, fn (Columns $talk): array => [TextInput::make($talk->speaker)->required()])->label('Opening talk'),
                ]),
                Form::make([
                    Toggle::make($post->published),
                    Group::belongsTo($post->author, fn (Columns $author): array => [TextInput::make($author->name)->required()])
                        ->disabledWhen(field($post->published)->isTrue()),
                ]),
            ],
        ];
    }
}
