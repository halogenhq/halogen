<?php

declare(strict_types=1);

namespace Halogen\Tests\Parity;

use Halogen\Action\UrlAction;
use Halogen\Eloquent\Columns;
use Halogen\Entries\CodeEntry;
use Halogen\Entries\ColorEntry;
use Halogen\Entries\FileEntry;
use Halogen\Entries\IconEntry;
use Halogen\Entries\ImageEntry;
use Halogen\Entries\Infolist;
use Halogen\Entries\KeyValueEntry;
use Halogen\Entries\ProgressEntry;
use Halogen\Entries\RepeatableEntry;
use Halogen\Entries\SparklineEntry;
use Halogen\Entries\TableColumn;
use Halogen\Entries\TextEntry;
use Halogen\Form\Fieldset;
use Halogen\Form\Grid;
use Halogen\Form\Group;
use Halogen\Form\Section;
use Halogen\Form\Tab;
use Halogen\Form\Tabs;
use Halogen\Schema\Alignment;
use Halogen\Schema\Color;
use Halogen\Schema\DateStyle;
use Halogen\Schema\FontFamily;
use Halogen\Schema\FontWeight;
use Halogen\Schema\Icon;
use Halogen\Schema\IconPosition;
use Halogen\Schema\IconSize;
use Halogen\Schema\Interval;
use Halogen\Schema\Language;
use Halogen\Schema\PhoneFormat;
use Halogen\Schema\TextSize;
use Halogen\Tests\Parity\Actions\Feature;

/** The infolists of the corpus, by the case that each builds. */
final class Infolists
{
    /** @return array<string, list<Infolist>> */
    public static function whole(): array
    {
        $post = new Columns(Post::class);
        $meetup = new Columns(Meetup::class);

        return [
            'entry-presentation' => [
                Infolist::make([
                    TextEntry::make($post->content)->html()->columnSpanFull(),
                    TextEntry::make($post->title)->size(TextSize::Lg)->weight(FontWeight::Semibold),
                    TextEntry::make($post->slug)->fontFamily(FontFamily::Mono)->icon(Icon::Link)->iconColor(Color::Primary)->iconPosition(IconPosition::After)->withoutWrap(),
                    TextEntry::make($post->excerpt)->words(4),
                    TextEntry::make($post->keywords)->separator()->badge(),
                    TextEntry::make($post->tags)->badge()->limitList(1)->expandableLimitedList(),
                    TextEntry::make($post->published_at)->since()->dateTooltip()->timezone('Asia/Ho_Chi_Minh'),
                    TextEntry::make($post->created_at)->dateTime()->dateStyle(DateStyle::Long)->timeStyle(DateStyle::Short),
                ]),
                Infolist::make([
                    ColorEntry::make($post->accent_color)->copyable(),
                    CodeEntry::make($post->schema_markup)->language(Language::Json),
                ]),
                Infolist::make([
                    IconEntry::make($post->status)->icons(['draft' => Icon::Pencil, 'published' => Icon::Check])->labels(['draft' => 'Draft', 'published' => 'Published'])->size(IconSize::Md),
                    IconEntry::boolean($post->featured)->labels([true => 'Featured', false => 'Not featured'])->iconOnly(),
                ]),
                Infolist::make([ImageEntry::make($post->gallery)->decorative()->square()->size(64)->imageWidth(64)->stacked()->ring(4)->overlap(12)->wrap()]),
                Infolist::make([
                    RepeatableEntry::make($post->credits)
                        ->schema(Credit::class, fn (Columns $credit): array => [TextEntry::make($credit->name), TextEntry::make($credit->role)])
                        ->table([TableColumn::make('Name')->width('12rem'), TableColumn::make('Role')->alignment(Alignment::End)])
                        ->withoutContainer(),
                ]),
                Infolist::make([
                    TextEntry::make($post->status)->badge()->colors(['draft' => Color::Gray])
                        ->colorUsing(fn (): Color => Color::Danger)->iconUsing(fn (): Icon => Icon::Clock)->tooltipUsing(fn (): string => 'Due yesterday'),
                    TextEntry::make($post->fee)->tooltip('Before tax')->tooltipUsing(fn (): null => null),
                    IconEntry::boolean($post->featured)->colorUsing(fn (): Color => Color::Warning)->iconUsing(fn (): Icon => Icon::Pin),
                ]),
                Infolist::make([
                    TextEntry::make($post->fee)->money('USD')->divideBy(100),
                    TextEntry::make($post->reading_time)->compact(),
                ]),
            ],
            'text-entry' => [
                Infolist::make([
                    TextEntry::make($post->title)->copyable()->urlUsing(fn (Post $post): string => "/blog/{$post->slug}")->openUrlInNewTab(),
                    TextEntry::make($post->status)->badge()->colors(['draft' => Color::Gray, 'published' => Color::Success])->icons(['published' => Icon::Check])->labels(['published' => 'Live']),
                    TextEntry::make($post->excerpt)->limit(80)->lineClamp(2)->helperText('The first lines.')->tooltip('As feeds show it'),
                    TextEntry::make($post->keywords)->placeholder('None')->inlineLabel(),
                    TextEntry::make($post->slug)->icon(Icon::Link)->color(Color::Primary)->hiddenLabel(),
                ]),
                Infolist::make([
                    TextEntry::make($post->published_at)->dateTime(),
                    TextEntry::make($post->embargo_on)->date(),
                    TextEntry::make($post->created_at)->since(),
                    TextEntry::make($post->updated_at)->time(),
                    TextEntry::make($post->reading_time)->numeric(0)->suffix(' min')->alignment(Alignment::End),
                    TextEntry::make($post->fee)->money('USD'),
                    TextEntry::make($post->id)->prefix('#'),
                ]),
                Infolist::make([
                    TextEntry::make($post->tags)->list(),
                    TextEntry::make($post->channels)->bulleted(),
                    TextEntry::make($post->gallery)->list()->limitList(1),
                ]),
                Infolist::make([
                    TextEntry::relationship($post->author->name)->avatar(),
                    TextEntry::computed('words', fn (Post $post): int => str_word_count((string) $post->content))->numeric(0),
                ]),
            ],
            'icon-entry' => [
                Infolist::make([
                    IconEntry::boolean($post->published),
                    IconEntry::boolean($post->featured)->trueIcon(Icon::Star)->falseIcon(Icon::StarOff)->trueColor(Color::Warning)->falseColor(Color::Gray),
                    IconEntry::make($post->status)->icons(['draft' => Icon::Pencil, 'published' => Icon::Check])->colors(['published' => Color::Success]),
                ]),
            ],
            'file-entry' => [
                Infolist::make([
                    FileEntry::make($post->gallery)->label('Slides')->disk('public'),
                    FileEntry::make($post->cover)->label('Poster')->disk('public')->placeholder('No poster'),
                ]),
            ],
            'image-entry' => [
                Infolist::make([
                    ImageEntry::make($post->cover)->alt("The post's cover")->size(160),
                    ImageEntry::make($post->gallery)->decorative()->circular()->stacked()->limit(2),
                ]),
                Infolist::make([
                    ImageEntry::loaded('photos', fn (): array => [])->size(40)->square()->wrap(),
                ]),
            ],
            'openable-images' => [
                Infolist::make([
                    ImageEntry::make($post->gallery)->label('Photos')->alt('The meetup')->openable(),
                ]),
            ],
            'progress-entry' => [
                Infolist::make([
                    ProgressEntry::make($post->position)->label('Checklist')->maxUsing(fn (Post $post): int => $post->position * 3),
                    ProgressEntry::make($post->reading_time)->maxValue(20)->color(Color::Info)->thresholds([100 => Color::Gray]),
                    ProgressEntry::make($post->fee)->max($post->reading_time),
                ]),
            ],
            'sparkline-entry' => [
                Infolist::make([
                    SparklineEntry::trend($post->comments->created_at)->label('Comments per week')->per(Interval::Week)->last(4),
                    SparklineEntry::loaded('views', fn (): array => [])->placeholder('Not measured')->color(Color::Info),
                ]),
            ],
            'key-value-entry' => [
                Infolist::make([KeyValueEntry::make($post->sources)->keyLabel('Outlet')->valueLabel('Link')]),
                Infolist::make([KeyValueEntry::make($post->links)]),
            ],
            'repeatable-entry' => [
                Infolist::make([
                    RepeatableEntry::make($meetup->agenda)
                        ->schema(Talk::class, fn (Columns $talk): array => [TextEntry::make($talk->title), TextEntry::make($talk->speaker)])
                        ->columns(2)
                        ->grid(2),
                ]),
            ],
            'infolist-layouts' => [
                Infolist::make([
                    Section::make('Details')->schema([TextEntry::make($post->title)]),
                    Section::make('Activity')->lazy()->schema([TextEntry::computed('comments', fn (): int => 0)]),
                    Fieldset::make('Money')->schema([TextEntry::make($post->fee)->money('USD')]),
                    Grid::make()->columns(2)->schema([TextEntry::make($post->slug), TextEntry::make($post->status)]),
                    Group::make()->schema([TextEntry::make($post->keywords)]),
                    Tabs::make([Tab::make('Search')->schema([TextEntry::make($post->excerpt)])]),
                ]),
                Infolist::make([
                    Section::make('Publishing')->columns(['default' => 1, 'md' => 2, '2xl' => 3])->schema([
                        TextEntry::make($post->slug),
                        TextEntry::make($post->status),
                        TextEntry::make($post->keywords),
                    ]),
                    Tabs::make([Tab::make('Search')->columns(2)->schema([TextEntry::make($post->title), TextEntry::make($post->excerpt)])]),
                ]),
            ],
            'infolist-section-actions' => [
                Infolist::make([
                    Section::make('Publishing')
                        ->headerActions([Feature::class, UrlAction::make('View on the blog')->url('https://forge.example/rust')->openUrlInNewTab()])
                        ->schema([TextEntry::make($post->title)]),
                ]),
            ],
        ];
    }

    /** @return array<string, array<int, Infolist>> Those of a file whose other cases are forms or lists. */
    public static function partial(): array
    {
        $post = new Columns(Post::class);

        return [
            'record-currency' => [1 => Infolist::make([
                TextEntry::make($post->fee)->moneyUsing(fn (): string => 'JPY'),
                TextEntry::make($post->reading_time)->label('Deposit')->money('EUR')->moneyUsing(fn (): null => null),
            ])],
            'minor-units' => [1 => Infolist::make([
                TextEntry::make($post->fee)->moneyUsing(fn (): string => 'JPY')->minorUnits(),
                TextEntry::make($post->reading_time)->label('Deposit')->money('EUR')->minorUnits(),
            ])],
            'record-peek' => [1 => Infolist::make([TextEntry::relationship($post->author->name)->label('Author')->peek()])],
            'codes' => [
                2 => Infolist::make([
                    TextEntry::make($post->keywords)->label('Country')->countryName(),
                    TextEntry::make($post->slug)->label('Time zone')->timeZoneName(),
                    TextEntry::make($post->status)->label('Currency')->currencyName(),
                    TextEntry::make($post->tags)->label('Languages')->languageName(),
                ]),
            ],
            'phone-input' => [
                4 => Infolist::make([
                    TextEntry::make($post->keywords)->label('Phone')->phone(),
                    TextEntry::make($post->slug)->label('Desk')->phone(PhoneFormat::National),
                ]),
            ],
        ];
    }

    /** The entries of a rich text's case that show plain ones, by their places. */
    public static function presented(): Infolist
    {
        $post = new Columns(Post::class);

        return Infolist::make([
            TextEntry::make($post->title)->size(TextSize::Lg)->weight(FontWeight::Semibold),
            TextEntry::make($post->slug)->icon(Icon::Link)->iconPosition(IconPosition::After)->iconColor(Color::Primary)->fontFamily(FontFamily::Mono)->withoutWrap(),
            TextEntry::make($post->excerpt)->words(4),
            TextEntry::make($post->keywords)->separator(',')->badge(),
            TextEntry::make($post->tags)->badge()->limitList(1)->expandableLimitedList(),
            TextEntry::make($post->published_at)->since()->dateTooltip()->timezone('Asia/Ho_Chi_Minh'),
            TextEntry::make($post->created_at)->dateTime()->dateStyle(DateStyle::Long)->timeStyle(DateStyle::Short),
        ]);
    }
}
