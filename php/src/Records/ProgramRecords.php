<?php

declare(strict_types=1);

namespace Halogen\Records;

use Closure;
use Halogen\Action\BoundActions;
use Halogen\Action\DeleteAction;
use Halogen\Action\InputClass;
use Halogen\Ai\ProgramAccess;
use Halogen\Ai\ProgramOperation;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Entries\Entry;
use Halogen\Entries\FileEntry;
use Halogen\Entries\ImageEntry;
use Halogen\Entries\RepeatableEntry;
use Halogen\Files\RecordFiles;
use Halogen\Form\CustomField;
use Halogen\Form\Field;
use Halogen\Form\FieldAt;
use Halogen\Form\FileUpload;
use Halogen\Form\FormTree;
use Halogen\Form\ListField;
use Halogen\Http\ActionRunner;
use Halogen\Http\ActionStates;
use Halogen\Http\FormRules;
use Halogen\Http\Links;
use Halogen\Http\ListQuery;
use Halogen\Http\ListTable;
use Halogen\Http\ListTables;
use Halogen\Http\RecordEntries;
use Halogen\Http\RecordForm;
use Halogen\Http\RecordList;
use Halogen\Http\RecordQuery;
use Halogen\Http\RecordValues;
use Halogen\Http\RecordVersion;
use Halogen\Http\RecordWriter;
use Halogen\Http\ResourceAccess;
use Halogen\Http\ResourceActions;
use Halogen\Http\StaleRecord;
use Halogen\I18n\Translations;
use Halogen\ResourceWithoutPages;
use Halogen\Schema\EntryStates;
use Halogen\Schema\Operation;
use Halogen\Schema\RecordGroup;
use Halogen\Stores\StoredRecord;
use Halogen\Support\Offered;
use Halogen\Support\RecordKey;
use Halogen\Table\Column;
use Halogen\Table\Lens;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Validation\ValidationException;

/**
 * Reads and writes a resource's records for a program, through what the panel's own pages read and write them with.
 *
 * @internal
 */
final readonly class ProgramRecords
{
    public function __construct(
        private ProgramGate $gate,
        private ResourceAccess $access,
        private ResourceActions $actions,
        private ActionRunner $runner,
        private ActionStates $states,
        private ListTables $tables,
        private RecordValues $values,
        private RecordEntries $entries,
        private RecordFiles $files,
        private RecordForm $form,
        private RecordWriter $writer,
        private ItemFiles $itemFiles,
        private ProgramFiles $programFiles,
    ) {}

    public function find(Exposed $at, string $key): Model
    {
        return RecordQuery::ofRoute($at->resource, $key)->firstOrFail();
    }

    /**
     * A page of the list, with the paginator's place in it.
     *
     * @param  array<string, mixed>  $asked  As `ListQuery::ofProgram()` takes it.
     * @param  string  $list  Where the program reads the list, which its cursor stays with.
     * @return array<string, mixed>
     *
     * @throws ValidationException
     */
    public function list(Exposed $at, array $asked, string $list): array
    {
        $this->gate->authorize($at, ProgramOperation::ViewAny);
        ListQuery::refuseUnknown($asked);
        $listed = $this->listed($at, $asked, $list);

        return [
            ...$listed->pagination,
            'data' => array_map(fn (array $row): object => (object) $row[1], $listed->rows),
            ...($listed->groups === null ? [] : ['groups' => $listed->groups]),
            ...($listed->summaries === null ? [] : ['summaries' => $listed->summaries]),
        ];
    }

    /**
     * @param  array<string, mixed>  $asked
     *
     * @throws ValidationException
     */
    public function listed(Exposed $at, array $asked, string $list, bool $isCounted = false): ListedPage
    {
        $this->gate->authorize($at, ProgramOperation::ViewAny);
        // A page reads a blank filter as none. A selection, which it would widen, refuses it.
        if (is_array($asked['filter'] ?? null)) {
            $asked['filter'] = array_filter($asked['filter'], fn (mixed $value): bool => $value !== null && $value !== [] && (! is_string($value) || trim($value) !== ''));
        }
        [$at, $table, $query] = $this->asked($at, $asked, $list);
        $page = new RecordList($at->resource, $table, $query, $this->access, $this->values, $this->states, BoundActions::none(), BoundActions::none(), perPage: $query->perPage);
        $represent = $at->representation();
        $records = $represent === null ? $page->models() : array_filter($page->models(), fn (Model $record): bool => $this->access->allows($at->resource, 'view', $record));
        $shown = $represent === null ? $page->rows() : [];
        $rows = [];
        foreach ($records as $place => $record) {
            $row = $represent === null ? $shown[$place]->attributes : $this->represented($at, $record, $represent);
            $rows[] = [$record, $represent === null && $at->address !== null ? $this->programFiles->ofRow($at, $record, $table->columns, $row) : $row];
        }
        $isSummed = in_array($asked['summaries'] ?? null, [true, 'true', '1'], true);
        $groups = $page->groups($isSummed);

        return new ListedPage($at, $table, $page->pagination(), $rows, $groups === null ? null : self::groupsOf($groups, array_keys($records)), $isSummed ? $page->tableSummaries() : null, $isCounted ? $page->count() : [null, false]);
    }

    /**
     * The groups of the rows that a page keeps.
     *
     * @param  list<RecordGroup>  $groups
     * @param  list<int>  $places  Where the rows were on the page.
     * @return list<RecordGroup>
     */
    private static function groupsOf(array $groups, array $places): array
    {
        $kept = [];
        $start = 0;
        foreach ($groups as $group) {
            $count = count(array_filter($places, fn (int $at): bool => $at >= $group->start && $at < $group->start + $group->count));
            if ($count > 0) {
                $kept[] = new RecordGroup($count, $group->key, $start, $group->title, $group->summaries);
                $start += $count;
            }
        }

        return $kept;
    }

    /** What names the record to the program: its key where the program reads no title, or a representation leaves it out. */
    public function title(Exposed $at, Model $record): string
    {
        return ($at->representation() === null && $this->gate->reads($at, $record) ? $this->values->title($at->resource, $record) : null) ?? self::key($record);
    }

    /**
     * What a program asks of the list, or of the lens that it names. A lens that the resource lacks, or that comes with a
     * tab, stays for the query to refuse.
     *
     * @param  array<string, mixed>  $asked
     * @return array{Exposed, ListTable, ListQuery}
     *
     * @throws ValidationException
     */
    public function asked(Exposed $at, array $asked, string $list): array
    {
        $lenses = $this->access->lenses($at->resource);
        $lens = isset($asked['tab']) ? null : array_find($lenses, fn (Lens $lens): bool => $lens->name === ($asked['lens'] ?? null));
        if ($lens !== null) {
            unset($asked['lens']);
            $at = $at->on($at->resource->through($lens));
        }
        $table = $this->tables->of($at->resource);
        $table = $table->asRows()->only(array_values(array_map(fn (Column $column): string => $column->name(), array_filter($table->columns, $at->tellsColumn(...)))));

        return [$at, $table, ListQuery::ofProgram($asked, $table, $lens === null ? $list : "{$list}#{$lens->name}", array_map(fn (Lens $one): string => $one->name, $lenses))];
    }

    /** @return array<string, mixed> */
    public function read(Exposed $at, Model $record): array
    {
        $this->gate->authorize($at, ProgramOperation::View, $record);

        return $this->attributes($at, $record);
    }

    /** @return array<string, mixed>|null Null where the token or the policy keeps the record from the program. */
    public function readBack(Exposed $at, Model $record): ?array
    {
        $found = RecordQuery::ofRoute($at->resource, self::key($record))->first();

        return $found !== null && $this->gate->reads($at, $found) ? $this->attributes($at, $found) : null;
    }

    public static function key(Model $record): string
    {
        return (string) RecordKey::of($record->getRouteKey());
    }

    public function version(Exposed $at, Model $record): int|string|null
    {
        return RecordVersion::of($at->resource, $record);
    }

    /**
     * @param  array<string, mixed>  $sent
     *
     * @throws ValidationException
     */
    public function create(Exposed $at, array $sent): Model
    {
        $at = $this->creating($at);

        return $this->writer->create($at->resource, fn (): array => $this->checked($at, $sent));
    }

    /**
     * Asks all that a create does, and creates nothing.
     *
     * @param  array<string, mixed>  $sent
     *
     * @throws ValidationException
     */
    public function checkCreate(Exposed $at, array $sent): WritePreview
    {
        $at = $this->creating($at);
        $values = $this->checked($at, $sent);

        return new WritePreview($at, null, $this->writer->preview($at->resource, null, $values), $values);
    }

    /**
     * Checks some of a form's values as its save would, beside the others that the form holds. Nothing is saved.
     *
     * @param  array<string, mixed>  $values
     * @param  list<string>  $paths  Those that it answers for, such as `title` or `chapters.2.title`.
     *
     * @throws ValidationException
     */
    public function checkValues(Exposed $at, ?Model $record, array $values, array $paths): void
    {
        try {
            $this->form->validate($values, $at->resource, $record);
        } catch (ValidationException $invalid) {
            /** @var array<string, list<string>> $errors */
            $errors = $invalid->errors();
            $own = array_filter($errors, fn (string $name): bool => array_any($paths, fn (string $path): bool => $name === $path || str_starts_with($name, "{$path}.")), ARRAY_FILTER_USE_KEY);
            if ($own !== []) {
                throw ValidationException::withMessages($own);
            }
        }
    }

    /**
     * The form that a program writes the record with, once the user may.
     *
     * @return array{Exposed, array<string, Field>} With its fields, by name.
     */
    public function formOf(Exposed $at, ?Model $record): array
    {
        $this->gate->authorize($at, $record === null ? ProgramOperation::Create : ProgramOperation::Update, $record);
        $this->access->authorizeSave($at->resource, $record);
        $at = $at->saving($record);

        return [$at, $this->writable($at, $record)];
    }

    private function creating(Exposed $at): Exposed
    {
        $this->gate->authorize($at, ProgramOperation::Create);
        $this->access->authorizeSave($at->resource, null);

        return $at->saving(null);
    }

    /**
     * @param  array<string, mixed>  $sent
     * @return array<string, mixed>
     */
    private function checked(Exposed $at, array $sent): array
    {
        return $this->form->validate($this->written($at, null, $sent), $at->resource, null);
    }

    /**
     * @param  array<string, mixed>  $sent
     * @param  (Closure(int|string|null): bool)|null  $matches  Whether the program wrote over the version. Null for any.
     *
     * @throws StaleVersion
     * @throws ValidationException
     */
    public function update(Exposed $at, Model $record, array $sent, ?Closure $matches): Model
    {
        [$at, $sent, $version] = $this->updating($at, $record, $sent, $matches);
        try {
            return $this->writer->update($at->resource, $record, $sent, fn (): ?string => $version === null ? null : (string) $version);
        } catch (StaleRecord) {
            throw new StaleVersion($at, $this->find($at, self::key($record)));
        }
    }

    /**
     * Asks all that an update does, and writes nothing.
     *
     * @param  array<string, mixed>  $sent
     * @param  (Closure(int|string|null): bool)|null  $matches
     *
     * @throws StaleVersion
     * @throws ValidationException
     */
    public function checkUpdate(Exposed $at, Model $record, array $sent, ?Closure $matches): WritePreview
    {
        [$at, $sent, $version] = $this->updating($at, $record, $sent, $matches);
        $values = $this->form->validate($sent, $at->resource, $record);

        return new WritePreview($at, $record, $this->writer->preview($at->resource, $record, $values), $values, $version);
    }

    /**
     * @param  array<string, mixed>  $sent
     * @param  (Closure(int|string|null): bool)|null  $matches
     * @return array{Exposed, array<string, mixed>, int|string|null}
     */
    private function updating(Exposed $at, Model $record, array $sent, ?Closure $matches): array
    {
        $this->gate->authorize($at, ProgramOperation::Update, $record);
        $this->access->authorizeSave($at->resource, $record);
        $version = $this->matched($at, $record, $matches);
        $at = $at->saving($record);

        return [$at, $this->written($at, $record, $sent), $version];
    }

    /**
     * @param  (Closure(int|string|null): bool)|null  $matches
     *
     * @throws StaleVersion
     */
    public function delete(Exposed $at, Model $record, ?Closure $matches): void
    {
        $this->gate->authorize($at, ProgramOperation::Delete, $record);
        $version = $this->matched($at, $record, $matches);
        $button = $at->resource->hasPages() ? $this->actions->onRecord($at->resource, 'delete') : null;
        $write = $button?->definition instanceof DeleteAction ? $button->definition->write : null;
        $delete = function (Model $locked) use ($at, $version, $write): void {
            if ($version !== null && $this->version($at, $locked) !== $version) {
                throw new StaleVersion($at, $locked);
            }
            $this->writer->delete($at->resource, $locked, write: $write);
        };
        $button !== null
            ? $this->runner->onLocked($at->resource, $button, $record, $delete)
            : StoredRecord::connection($at->resource, $record)->transaction(fn () => $delete($this->writer->lock($at->resource, $record)));
    }

    /**
     * Asks all that a delete does, and deletes nothing.
     *
     * @param  (Closure(int|string|null): bool)|null  $matches
     * @return int|string|null The record's version.
     *
     * @throws StaleVersion
     */
    public function checkDelete(Exposed $at, Model $record, ?Closure $matches): int|string|null
    {
        $this->gate->authorize($at, ProgramOperation::Delete, $record);
        if ($at->resource->hasPages()) {
            $this->access->authorizeAction($at->resource, $this->actions->onRecord($at->resource, 'delete'), $record);
        }

        return $this->matched($at, $record, $matches);
    }

    /**
     * The version that the write goes over, which the writer compares with the locked row's.
     *
     * @param  (Closure(int|string|null): bool)|null  $matches
     *
     * @throws StaleVersion
     */
    private function matched(Exposed $at, Model $record, ?Closure $matches): int|string|null
    {
        if ($matches === null) {
            return null;
        }
        $version = $this->version($at, $record);

        return $matches($version) ? $version : throw new StaleVersion($at, $record);
    }

    /**
     * The fields that a program may write, by name.
     *
     * @return array<string, Field>
     */
    public function writable(Exposed $at, ?Model $record): array
    {
        $fields = FormRules::writable($this->form->fields($at->resource, $record), $record === null ? Operation::Create : Operation::Edit, $at->resource->resolveForm()->fields);

        return array_filter($fields, fn (Field $field): bool => ! self::isOfPages($field));
    }

    /**
     * The fields that a write requires and only the panel's pages fill: a file, a password of the user's own, or one that
     * the resource withholds.
     *
     * @return list<string>
     */
    public static function requiredOfPages(Exposed $at, Operation $operation): array
    {
        $required = array_filter($at->resource->resolveForm()->fields, fn (Field $field): bool => $field->requiresOn($operation)
            && (self::isOfPages($field) && ($operation === Operation::Create || ! $field instanceof FileUpload)
                || $operation === Operation::Create && $at->resource->withholds($field->name(), $field->column)));

        return array_values(array_map(fn (Field $field): string => "`{$field->name()}`", $required));
    }

    /** Whether only the panel's pages write the field: they upload its files, or ask for the user's own password. */
    public static function isOfPages(Field $field): bool
    {
        return self::isFile($field) || RecordForm::isCurrentPassword($field);
    }

    /** Whether the field's value is a file, or the upload that a custom field hands to an action. An editor's is its text. */
    public static function isFile(Field $field): bool
    {
        return $field instanceof FileUpload || $field instanceof CustomField && $field->takesFiles() && $field->related === null;
    }

    /**
     * What a program sent, by the form's fields.
     *
     * @param  array<string, mixed>  $sent
     * @return array<string, mixed>
     *
     * @throws ValidationException
     */
    private function written(Exposed $at, ?Model $record, array $sent): array
    {
        $operation = $record === null ? Operation::Create : Operation::Edit;
        $required = self::requiredOfPages($at, $operation);
        if ($required !== []) {
            throw ValidationException::withMessages(['' => sprintf('A record can\'t be %s here: it requires %s, which only the panel\'s pages fill.', $record === null ? 'created' : 'updated', implode(', ', $required))]);
        }
        $input = $at->access->input;
        if ($input !== null) {
            $sent = self::ofInput($input, $sent);
        }
        $whole = $at->resource instanceof ResourceWithoutPages ? $at->resource->input() : null;
        $refused = $whole === null || $input !== null ? [] : InputClass::refusals($whole, $sent);
        if ($refused !== []) {
            throw ValidationException::withMessages($refused);
        }
        $fields = $this->writable($at, $record);
        self::refuseUnknown($sent, array_keys($fields), $input === null ? '' : null);

        if ($at->address !== null && $record !== null) {
            $sent = $this->programFiles->received($at, $record, array_values($fields), $sent);
        }

        return $this->itemFiles->received($record, array_values($fields), $sent, $at->address !== null);
    }

    /**
     * @param  array<string, mixed>  $sent
     * @return array<string, mixed>
     *
     * @throws ValidationException
     */
    public static function ofInput(Closure $input, array $sent): array
    {
        $class = ProgramAccess::inputOf($input);
        $refused = InputClass::refusals($class, $sent);
        if ($refused !== []) {
            throw ValidationException::withMessages($refused);
        }

        /** @var array<string, mixed> */
        return (array) $input(InputClass::make($class, $sent));
    }

    /**
     * @param  array<mixed>  $sent
     * @param  list<string>  $names
     * @param  string|null  $under  Where the names are in the body, or null for one that the host's own input gave.
     *
     * @throws ValidationException
     */
    public static function refuseUnknown(array $sent, array $names, ?string $under): void
    {
        $unknown = array_diff(array_map(strval(...), array_keys($sent)), $names);
        if ($unknown !== []) {
            throw ValidationException::withMessages(array_combine(
                array_map(fn (string $name): string => $under === null ? '' : $under.$name, $unknown),
                array_map(fn (string $name): string => "`{$name}` isn't a field that this write takes.".Offered::names('fields', $names), $unknown),
            ));
        }
    }

    /**
     * What a program gets of a record that it may read.
     *
     * @return array<string, mixed>
     */
    private function attributes(Exposed $at, Model $record): array
    {
        $represent = $at->representation();
        if ($represent !== null) {
            return $this->represented($at, $record, $represent);
        }
        $title = $at->resource->resolveRecordTitle()?->name();
        $infolist = $at->resource->resolveInfolist();
        $own = $this->values->attributes($record, array_values(array_diff(array_filter([$record->getKeyName(), $record->getRouteKeyName(), $title]), $at->access->withheld)));
        if ($title !== null && array_key_exists($title, $own) && Translations::current()->translates($record, $title)) {
            [$own] = $this->values->translated($record, [$title], $own);
        }

        return [
            ...$own,
            ...($infolist === null ? $this->ofForm($at, $record) : $this->ofEntries($at, $record, $record, $infolist->entries, $this->entries->whole($at->resource, $infolist, $record))),
        ];
    }

    /**
     * What the host's class says of the record, without a value under the name of one that the user doesn't see.
     *
     * @param  Closure(Model): object  $represent
     * @return array<string, mixed>
     */
    private function represented(Exposed $at, Model $record, Closure $represent): array
    {
        $values = json_decode((string) json_encode($represent($record), JSON_THROW_ON_ERROR), true);
        $seen = array_map(fn (Field $field): string => $field->name(), $this->form->fields($at->resource, $record));
        $unseen = array_diff(array_map(fn (Field $field): string => $field->name(), $at->resource->resolveForm()->fields), $seen);

        /** @var array<string, mixed> */
        return array_diff_key((array) $values, array_flip([...$at->access->withheld, ...$unseen, ...$record->getHidden()]));
    }

    /** @return array<string, mixed> */
    private function ofForm(Exposed $at, Model $record): array
    {
        $fields = array_values(array_filter($this->form->fields($at->resource, $record), fn (Field $field): bool => $at->address !== null || ! $field instanceof FileUpload || $field->storage()->isPublic()));
        if ($at->access->withheld === []) {
            $values = $this->values->form($at->resource, $record, $fields)->attributes;
            if ($at->address !== null) {
                return $this->programFiles->ofForm($at, $record, $fields, $values);
            }

            // An item's file that isn't public has no URL here, and its path is nobody's business.
            return FormTree::map($fields, $values, fn (FieldAt $file): array => $file->field instanceof FileUpload && ! $file->field->storage()->isPublic() ? [$file->field->name() => null] : []);
        }
        // A closure or a hook may read what the resource withholds, so the record speaks for itself.
        $own = array_filter($fields, fn (Field $field): bool => ! $field->isWriteOnly() && ! $field->isInput() && $field->related === null && ! $field instanceof ListField && $field->column instanceof ModelColumn);
        $links = Links::of($fields);
        $translated = array_values(array_map(fn (Field $field): string => $field->name(), array_filter($own, fn (Field $field): bool => $field->isTranslatable())));
        $names = array_diff(array_map(fn (Field $field): string => $field->name(), $own), array_keys($links), $translated);

        $attributes = $this->values->attributes($record, array_values($names));

        return [
            ...array_combine($translated, array_map(fn (string $name): object => (object) Translations::current()->all($record, $name), $translated)),
            ...($at->address === null ? $attributes : $this->programFiles->ofForm($at, $record, $fields, $attributes)),
            ...array_map(fn ($link): array => Links::keys($record, $link), $links),
            ...$this->values->related($record, $fields),
        ];
    }

    /**
     * @param  Model|array<mixed>  $of  The record, or an item that it shows.
     * @param  list<Entry>  $entries
     * @param  string  $path  Where the item is, as in `speakers.0.`, or empty for the record.
     * @return array<string, mixed>
     */
    private function ofEntries(Exposed $at, Model $record, Model|array $of, array $entries, EntryStates $states, string $path = ''): array
    {
        $values = [];
        foreach ($entries as $entry) {
            $name = $entry->name();
            if (! array_key_exists($name, $states->values->entries)
                || $path === '' && $at->resource->withholds($name, $entry->column)
                || ! $at->tellsEntry($entry)) {
                continue;
            }
            $value = $states->values->entries[$name];
            $renderer = $entry->renderer(Operation::View);
            if ($renderer?->storage()?->isPublic() === false) {
                // Without a record that lets them in, no image of the text has a URL.
                $value = $path !== '' || ! $renderer->column instanceof ModelColumn ? null : $this->files->text(null, null, $renderer, $this->values->attributes($record, [$name])[$name] ?? null);
            }
            if ($at->address !== null && ($entry instanceof ImageEntry || $entry instanceof FileEntry)) {
                $value = $this->programFiles->ofEntry($at, $record, $of, $entry, $value, $path.$name);
            }
            if ($entry instanceof RepeatableEntry && is_array($value)) {
                $items = $at->address === null ? [] : $this->programFiles->itemsOf($of, $entry);
                $value = array_map(
                    fn (mixed $item, int $index): object => (object) ($item instanceof EntryStates ? $this->ofEntries($at, $record, $items[$index] ?? [], $entry->entries(), $item, "{$path}{$name}.{$index}.") : []),
                    array_values($value),
                    array_keys(array_values($value)),
                );
            }
            $values[$name] = $value;
        }

        return $values;
    }
}
