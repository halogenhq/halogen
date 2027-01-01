<?php

declare(strict_types=1);

namespace Halogen\Screens;

use Closure;
use Halogen\Action\BoundActions;
use Halogen\Ai\Tools\ShownComponents;
use Halogen\Entries\CodeEntry;
use Halogen\Entries\CustomEntry;
use Halogen\Entries\Entry;
use Halogen\Entries\FileEntry;
use Halogen\Entries\ImageEntry;
use Halogen\Entries\Infolist;
use Halogen\Entries\RepeatableEntry;
use Halogen\Form\ChoosesRecords;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Field;
use Halogen\Form\MorphKey;
use Halogen\Form\OfferedRecords;
use Halogen\Form\RichEditor;
use Halogen\Http\ActionStates;
use Halogen\Http\ListQuery;
use Halogen\Http\ListTable;
use Halogen\Http\ListTables;
use Halogen\Http\RecordEntries;
use Halogen\Http\RecordForm;
use Halogen\Http\RecordList;
use Halogen\Http\RecordValues;
use Halogen\Http\ResourceAccess;
use Halogen\Http\ResourceSchema;
use Halogen\Records\Exposed;
use Halogen\Records\ProgramRecords;
use Halogen\Schema\Absent;
use Halogen\Schema\CellState;
use Halogen\Schema\Component;
use Halogen\Schema\DateFormat;
use Halogen\Schema\DateTimePicker as DateTimePickerSchema;
use Halogen\Schema\EntryBase;
use Halogen\Schema\EntryStates;
use Halogen\Schema\IconEntry;
use Halogen\Schema\Infolist as InfolistSchema;
use Halogen\Schema\Map;
use Halogen\Schema\Operation;
use Halogen\Schema\RecordPeek;
use Halogen\Schema\RecordView;
use Halogen\Schema\ResourceRecord;
use Halogen\Schema\SelectOption;
use Halogen\Schema\TableWidgetData;
use Halogen\Schema\TextEntry as TextEntrySchema;
use Halogen\Schema\TextFormat;
use Halogen\Table\Column;
use Halogen\Table\CustomColumn;
use Halogen\Table\ImageColumn;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Pagination\LengthAwarePaginator;
use Illuminate\Pagination\Paginator;
use Illuminate\Support\Str;

/**
 * What a card in an AI client draws of a table and of a record: what the program reads of it, without what the card has
 * no server for, such as its actions, its files and the host's own components.
 *
 * @internal
 */
final readonly class CardParts
{
    public const int ROWS = 10;

    private const int LONGEST_TEXT = 500;

    private const array COLUMNS = ['default' => 1, 'md' => 2];

    public function __construct(
        private ResourceAccess $access,
        private RecordValues $values,
        private ActionStates $states,
        private ResourceSchema $schema,
        private ListTables $tables,
        private RecordEntries $entries,
        private RecordForm $form,
        private ProgramRecords $records,
    ) {}

    /** Whether the caller reads the column, and the card has the code that draws it. */
    public static function draws(Exposed $at, Column $column): bool
    {
        return $at->tellsColumn($column) && ! $column instanceof ImageColumn && ! $column instanceof CustomColumn;
    }

    /**
     * @param  Closure(OfferedRecords): bool  $names  Whether the program reads the records that a column chooses.
     * @return array{TableWidgetData, int|null} With how many records match.
     */
    public function table(Exposed $at, ListTable $table, ListQuery $asked, string $listUrl, Closure $names): array
    {
        $none = BoundActions::none();
        $most = min(self::ROWS, $asked->perPage ?? self::ROWS);
        $list = new RecordList($at->resource, $table, $asked, $this->access, $this->values, $this->states, $none, $none, perPage: $most);
        $html = array_map(fn (Column $column): string => $column->name(), array_filter($table->columns, fn (Column $column): bool => $column instanceof TextColumn && $column->rendersHtml()));
        $chosen = self::isWhole($at) ? [] : self::chosenBy($at, $names);
        $rows = array_map(fn (ResourceRecord $row): ResourceRecord => self::isWhole($at)
            ? new ResourceRecord(self::cut($row->attributes, $html), $row->title, $row->cells, $row->currencies, locales: $row->locales, maxValues: $row->maxValues, color: $row->color)
            : new ResourceRecord(self::cut($row->attributes, $html), $row->title, self::named($row->cells, $chosen), locales: $row->locales), $list->rows());
        [$count] = $list->count();
        [$icons, $urls] = [self::isWhole($at) ? $list->iconNodes() : new Map, self::isWhole($at) || $table->declared->recordUrl === null ? $list->urlsOutsideTheList() : null];

        return [new TableWidgetData(
            can: new Map,
            paginated: false,
            query: $list->query(),
            recordActions: new Map,
            records: $count === null ? new Paginator($rows, $most, 1, ['path' => $listUrl]) : new LengthAwarePaginator($rows, $count, $most, 1, ['path' => $listUrl]),
            resource: $this->schema->inWidget($at->resource, $table->still(), $none),
            recordIconNodes: $icons->entries === [] ? Absent::Property : $icons,
            recordUrls: $urls ?? Absent::Property,
            summaries: $list->tableSummaries() ?? Absent::Property,
        ), $count];
    }

    /**
     * @param  Model  $record  One that the program may read.
     * @param  Closure(OfferedRecords): bool  $names  Whether it reads the records that a field chooses.
     */
    public function record(Exposed $at, Model $record, Closure $names): RecordView
    {
        $peek = $this->peek($at, $record, $names);
        $title = $this->values->title($at->resource, $record);
        $attributes = [$record->getRouteKeyName() => ProgramRecords::key($record)];
        foreach ($peek->states->values->entries as $name => $value) {
            if (self::isWhole($at) || $name === '$locales' || ! str_starts_with((string) $name, '$')) {
                $attributes[(string) $name] = $value;
            }
        }

        return new RecordView(
            entryUrls: self::isWhole($at) ? $peek->states->urls : new Map,
            record: new ResourceRecord($attributes, title: $title ?? Absent::Property),
            resource: $this->schema->inCard($at->resource, $this->tables->of($at->resource)->still(), $peek),
        );
    }

    /** Whether a program may have what the host's closures give a value, such as its tooltip: one may read a withheld column. */
    private static function isWhole(Exposed $at): bool
    {
        return $at->access->withheld === [];
    }

    /**
     * The fields that choose records which the program reads.
     *
     * @param  Closure(OfferedRecords): bool  $names
     * @return list<string>
     */
    private static function chosenBy(Exposed $at, Closure $names): array
    {
        $fields = array_filter($at->resource->resolveForm()->fields, fn (Field $field): bool => $field instanceof ChoosesRecords && ($offered = $field->relatedRecords()) !== null && $names($offered));

        return array_values(array_map(fn (Field $field): string => $field->name(), $fields));
    }

    /**
     * The titles of the records that the columns named by `$chosen` choose, without what a closure of the host's gives.
     *
     * @param  Map<CellState>|Absent  $cells
     * @param  list<string>  $chosen
     * @return Map<CellState>|Absent
     */
    private static function named(Map|Absent $cells, array $chosen): Map|Absent
    {
        $named = [];
        foreach ($cells instanceof Map ? $cells->entries : [] as $name => $cell) {
            if ($cell->label !== Absent::Property && in_array($name, $chosen, true)) {
                $named[$name] = new CellState(label: $cell->label);
            }
        }

        return $named === [] ? Absent::Property : new Map($named);
    }

    /** @param Closure(OfferedRecords): bool $names */
    private function peek(Exposed $at, Model $record, Closure $names): RecordPeek
    {
        $infolist = $at->resource->resolveInfolist();
        if ($infolist === null) {
            return $this->ofForm($at, $record, $names);
        }
        $shown = array_filter($infolist->entries, fn (Entry $entry): bool => self::tells($at, $entry));
        $names = array_values(array_map(fn (Entry $entry): string => $entry->name(), $shown));
        // Without a name, a peek shows every entry.
        $peek = $names === [] ? new RecordPeek(new InfolistSchema(new Map(self::COLUMNS), []), new EntryStates(new Map, new Map)) : $this->entries->peek($at->resource, $infolist, $record, $names);
        $html = array_map(fn (Entry $entry): string => $entry->name(), array_filter($shown, fn (Entry $entry): bool => $entry->renderer(Operation::View) !== null));

        return new RecordPeek(new InfolistSchema(new Map(self::COLUMNS), $peek->infolist->components, $peek->infolist->locales), new EntryStates($peek->states->urls, new Map(self::cut($peek->states->values->entries, $html)), $peek->states->iconNodes), $peek->iconNodes);
    }

    private static function tells(Exposed $at, Entry $entry): bool
    {
        return match (true) {
            $entry instanceof ImageEntry, $entry instanceof FileEntry, $entry instanceof CustomEntry, $entry instanceof CodeEntry => false,
            // Its items' entries name columns of their own.
            $entry instanceof RepeatableEntry => self::isWhole($at) && array_all($entry->entries(), fn (Entry $one): bool => self::tells($at, $one)),
            default => $at->tellsEntry($entry) && ! $at->resource->withholds($entry->name(), $entry->column),
        };
    }

    /**
     * The form of a record without an infolist, each value as get-record answers it, or the label of a choice.
     *
     * @param  Closure(OfferedRecords): bool  $names
     */
    private function ofForm(Exposed $at, Model $record, Closure $names): RecordPeek
    {
        $held = $this->records->read($at, $record);
        $fields = array_filter($this->form->fields($at->resource, $record), fn (Field $field): bool => array_key_exists($field->name(), $held) && $field->showsOn(Operation::View)
            && ! $field instanceof MorphKey && (! $field instanceof ChoosesRecords || ($offered = $field->relatedRecords()) === null || $names($offered)));
        $offered = ShownComponents::in(array_values(array_map(fn (Field $field): mixed => $field->toSchema(), $fields)), array_map(fn (Field $field): string => $field->name(), $fields));
        $labels = $this->form->labels(array_values($fields), $held, Operation::View)->entries;
        $components = $values = [];
        foreach ($fields as $field) {
            $name = $field->name();
            $value = self::chosen($held[$name], $labels[$name] ?? null, $offered->options($name));
            if (is_array($value) ? ! array_is_list($value) || array_any($value, fn (mixed $one): bool => ! is_scalar($one)) : $value !== null && ! is_scalar($value)) {
                continue;
            }
            $values[$name] = $field instanceof RichEditor && is_string($value) ? self::plain($value) : $value;
            $components[] = self::entry($field, $value);
        }

        return new RecordPeek(new InfolistSchema(new Map(self::COLUMNS), $components), new EntryStates(new Map, new Map(self::cut($values, []))));
    }

    private static function entry(Field $field, mixed $value): Component
    {
        $base = new EntryBase($field->resolvedLabel(), $field->name());

        return is_bool($value) ? new IconEntry($base, boolean: true) : new TextEntrySchema($base, match (true) {
            is_array($value) => new TextFormat(badge: true),
            $field instanceof DateTimePicker => self::moment($field->toSchema()),
            default => new TextFormat,
        });
    }

    private static function moment(DateTimePickerSchema $picker): TextFormat
    {
        // A day is the one that the moment behind it has in UTC, as its picker shows it.
        return $picker->withoutTime === true
            ? new TextFormat(format: DateFormat::Date, timezone: 'UTC')
            : new TextFormat(format: DateFormat::DateTime, timezone: $picker->timezone);
    }

    /**
     * The labels of what a field holds, where it has some.
     *
     * @param  array<string>  $offered  Those of its own options, by value.
     */
    private static function chosen(mixed $value, mixed $label, array $offered): mixed
    {
        if (is_string($label)) {
            return $label;
        }
        foreach (is_array($label) ? $label : [] as $option) {
            $offered += $option instanceof SelectOption ? [$option->value => $option->label] : [];
        }
        $of = fn (mixed $one): mixed => is_scalar($one) && ! is_bool($one) ? $offered[(string) $one] ?? $one : $one;

        return is_array($value) && array_is_list($value) ? array_map($of, $value) : $of($value);
    }

    /**
     * @template TKey of array-key
     *
     * @param  array<TKey, mixed>  $values
     * @param  array<string>  $html  Those that hold HTML.
     * @return array<TKey, mixed>
     */
    private static function cut(array $values, array $html): array
    {
        $cut = [];
        foreach ($values as $name => $value) {
            $cut[$name] = is_string($value) && in_array($name, $html, true) ? self::safe($value) : self::short($value);
        }

        return $cut;
    }

    private static function short(mixed $value): mixed
    {
        return match (true) {
            is_string($value) => Str::limit($value, self::LONGEST_TEXT, '…'),
            is_array($value) => array_map(self::short(...), $value),
            $value instanceof EntryStates => new EntryStates($value->urls, new Map(array_map(self::short(...), $value->values->entries)), $value->iconNodes),
            default => $value,
        };
    }

    /** HTML that loads nothing, or its text where it is too long to cut. */
    private static function safe(string $html): string
    {
        $html = (string) preg_replace('/<img\b[^>]*>/i', '', $html);

        return mb_strlen($html) <= self::LONGEST_TEXT ? $html : e(Str::limit(self::plain($html), self::LONGEST_TEXT, '…'));
    }

    private static function plain(string $html): string
    {
        return Str::squish(html_entity_decode(strip_tags(str_replace('<', ' <', $html))));
    }
}
