<?php

declare(strict_types=1);

namespace Halogen\Files;

use Closure;
use Halogen\Action\BoundAction;
use Halogen\Collaboration\Document;
use Halogen\Collaboration\Documents;
use Halogen\Collaboration\DraftFiles;
use Halogen\Events\FilesNotDeleted;
use Halogen\Form\CustomField;
use Halogen\Form\Field;
use Halogen\Form\FieldAt;
use Halogen\Form\FileUpload;
use Halogen\Form\FormTree;
use Halogen\Form\ItemForm;
use Halogen\Form\ListField;
use Halogen\Http\Catalog;
use Halogen\Http\RelatedItems;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Relations\ManagedResource;
use Halogen\Resource;
use Halogen\Schema\Operation;
use Halogen\Stores\StoredRecord;
use Halogen\Support\Dispatch;
use Illuminate\Container\Attributes\Scoped;
use Illuminate\Contracts\Support\Arrayable;
use Illuminate\Contracts\Validation\Factory;
use Illuminate\Database\Connection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Auth;
use Illuminate\Validation\ValidationException;
use RuntimeException;
use SensitiveParameter;
use Throwable;

/**
 * Turns the tokens of a write into files of the record's own. The disk follows the database: a rollback deletes what the
 * write stored, and only a commit deletes the uploads that it took and the files that it replaced.
 *
 * @internal
 */
#[Scoped]
final readonly class FileSaves
{
    public function __construct(
        private Uploads $uploads,
        private PanelResources $resources,
        private RelatedItems $related,
        private Factory $validator,
        private Documents $documents,
        private DraftFiles $drafts,
        private PanelDefinition $panel,
        private ModalUploads $modal,
    ) {}

    /**
     * What is wrong with a value that the browser sent. It may name a file that the record holds in this field, and else
     * only an upload of the user's own that passes the field's rules.
     *
     * @param  Resource<*>  $resource
     * @param  string  $place  Where the field is in the form.
     * @param  list<string>  $held
     * @param  Model|null  $record  The one that the save is of.
     */
    public function problem(Resource $resource, Field&HoldsFiles $field, string $place, mixed $value, array $held, ?BoundAction $action = null, ?Model $record = null): ?string
    {
        $document = $action === null ? $this->documents->of($resource, $record, $field, $place) : null;
        // A list may hold what is no file at all, and an editor's text is no file's name.
        $files = $field instanceof FileUpload ? array_values(is_array($value) ? $value : [$value]) : $field->filesIn($value);
        foreach ($files as $file) {
            if (in_array($file, $held, true)) {
                continue;
            }
            $upload = is_string($file) && $field->takesFiles() ? $this->uploads->waiting($file, Uploads::target($resource->path(), $place, $action), $document) : null;
            if ($upload === null) {
                return $this->refusal($field);
            }
            $problem = $this->validator->make(['file' => $upload->file()], ['file' => ['bail', ...$field->fileRules()]], attributes: ['file' => $field->attribute()])->errors()->first();
            if ($problem !== '') {
                return $problem;
            }
        }

        return null;
    }

    /**
     * The files that the browser may send back, by the field's place: the record's, or those that a new one starts with. An
     * item keeps those of any of the list's, since the user moves and copies them.
     *
     * @param  list<Field>  $fields
     * @return array<string, list<string>>
     */
    public function held(array $fields, ?Model $record): array
    {
        return array_map(fn (array $names): array => array_map(strval(...), array_keys($names)), $this->namesHeld($fields, $record));
    }

    /**
     * Call it in the write's transaction, on the record as it is there.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<Field>  $fields
     * @param  array<string, mixed>  $attributes  What the form submitted.
     * @return array<string, mixed>
     *
     * @throws ValidationException
     */
    public function store(Resource $resource, array $fields, Model $record, array $attributes): array
    {
        /** @var list<array{FileStorage, string}> $stored */
        $stored = [];
        StoredRecord::connection($resource, $record)->afterRollBack(function () use (&$stored): void {
            self::discard($stored);
        });
        /** @var array<string, WaitingUpload> $taken */
        $taken = [];
        /** @var list<array{Document, array<string, array{string, ?string}>}> $attached */
        $attached = [];
        $written = self::written($fields, $attributes, $record->exists ? Operation::Edit : Operation::Create);
        $held = $this->namesHeld($written, $record);
        $attributes = FormTree::map($written, $attributes, function (FieldAt $at) use ($resource, $record, $held, &$stored, &$taken, &$attached): array {
            $document = $this->documents->of($resource, $record, $at->field, $at->place);
            [$values, $files] = $this->take($resource, $at, $held[$at->place] ?? [], null, $stored, $taken, $document);
            if ($document !== null && $files !== []) {
                $attached[] = [$document, $files];
            }

            return $values;
        });
        $kept = self::filesOf($written, $attributes);
        StoredRecord::connection($resource, $record)->afterCommit(function () use ($resource, &$taken, &$attached, $written, $held, $kept): void {
            foreach ($attached as [$document, $files]) {
                if (! $this->drafts->settle($document, $files)) {
                    $taken = array_diff_key($taken, $files);
                }
            }
            self::release($taken);
            foreach (FormTree::declared($written) as $place => $field) {
                if ($field instanceof HoldsFiles) {
                    $this->forget($resource, $field, array_diff(array_map(strval(...), array_keys($held[$place] ?? [])), $kept[$place] ?? []));
                }
            }
        });

        return $attributes;
    }

    /**
     * The fields that the attributes come from. Two fields may write one column, each on pages of its own, and only the
     * page's own takes the uploads.
     *
     * @param  list<Field>  $fields
     * @param  array<string, mixed>  $attributes
     * @return list<Field>
     */
    private static function written(array $fields, array $attributes, Operation $operation): array
    {
        $written = array_filter($fields, fn (Field $field): bool => array_key_exists($field->name(), $attributes));
        $shown = array_map(fn (Field $field): string => $field->name(), array_filter($written, fn (Field $field): bool => $field->showsOn($operation)));

        return array_values(array_filter($written, fn (Field $field): bool => $field->showsOn($operation) || ! in_array($field->name(), $shown, true)));
    }

    /**
     * The values without the files that they name, for a form that can take none of a record's.
     *
     * @param  list<Field>  $fields
     * @param  array<string, mixed>  $values
     * @return array<string, mixed>
     */
    public static function withoutFiles(array $fields, array $values): array
    {
        return FormTree::map($fields, $values, fn (FieldAt $at): array => $at->field instanceof HoldsFiles ? [$at->field->name() => $at->field->withFiles($at->value, [])] : []);
    }

    /**
     * Runs an action with the files that its modal uploaded, which it deletes again where the run fails. The action holds
     * them from then on.
     *
     * @template TResult
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<Field>  $fields
     * @param  array<string, mixed>  $values  What the modal submitted.
     * @param  Connection|null  $transaction  The one whose transaction the run is in, or null for a run in none.
     * @param  Closure(array<string, mixed>): TResult  $run
     * @return TResult
     *
     * @throws ValidationException
     */
    public function storeModal(Resource $resource, BoundAction $action, array $fields, #[SensitiveParameter] array $values, ?Connection $transaction, Closure $run): mixed
    {
        /** @var list<array{FileStorage, string}> $stored */
        $stored = [];
        /** @var array<string, WaitingUpload> $taken */
        $taken = [];
        $transaction?->afterRollBack(function () use (&$stored): void {
            self::discard($stored);
        });
        try {
            $held = $this->namesHeld($fields, null);
            $named = FormTree::map($fields, $values, function (FieldAt $at) use ($resource, $action, $held, &$stored, &$taken): array {
                return $this->take($resource, $at, $held[$at->place] ?? [], $action, $stored, $taken)[0];
            });
            $handed = array_filter(iterator_to_array(FormTree::declared($fields)), fn (Field $field): bool => $field instanceof CustomField && $field->takesFiles());
            $result = $handed === [] ? $run($named) : $this->modal->during(function (string $token) use ($resource, $action, $handed, $values, &$taken): WaitingUpload {
                return $taken[$token] = $this->handed($resource, $action, $handed, $values, $token);
            }, fn (): mixed => $run($named));
        } catch (Throwable $failure) {
            if ($transaction === null) {
                self::discard($stored);
            }

            throw $failure;
        }
        $transaction === null ? self::release($taken) : $transaction->afterCommit(fn () => self::release($taken));

        return $result;
    }

    /**
     * The upload of a modal's custom field, which the action stores itself.
     *
     * @param  Resource<*>  $resource
     * @param  non-empty-array<string, CustomField>  $fields  By their places.
     * @param  array<string, mixed>  $values  What the modal submitted.
     *
     * @throws ValidationException
     */
    private function handed(Resource $resource, BoundAction $action, array $fields, #[SensitiveParameter] array $values, string $token): WaitingUpload
    {
        foreach ($fields as $place => $field) {
            $upload = $this->uploads->waiting($token, Uploads::target($resource->path(), $place, $action));
            if ($upload !== null && ! $this->validator->make(['file' => $upload->file()], ['file' => ['bail', ...$field->fileRules()]])->fails()) {
                return $upload;
            }
        }
        $top = fn (string $place): string => explode('.', $place)[0];
        $place = array_find_key($fields, fn (CustomField $field, string $place): bool => str_contains(json_encode($values[$top($place)] ?? null, JSON_THROW_ON_ERROR | JSON_UNESCAPED_SLASHES), $token)) ?? array_key_first($fields);

        throw ValidationException::withMessages([$top($place) => $this->refusal($fields[$place])]);
    }

    /**
     * Stores the uploads that the field's value names, among the paths that it keeps.
     *
     * @param  Resource<*>  $resource
     * @param  array<string, string|null>  $held  The name of each file that the field holds, by path.
     * @param  list<array{FileStorage, string}>  $stored  Takes each file before it is written, so that a write that fails leaves none.
     * @param  array<string, WaitingUpload>  $taken
     * @param  Document|null  $document  The one that the field shares.
     * @return array{array<string, mixed>, array<string, array{string, ?string}>} The values of the field's columns, and the path and the public URL of each file that it stored, by its token.
     *
     * @param-out list<array{FileStorage, string}> $stored
     * @param-out array<string, WaitingUpload> $taken
     */
    private function take(Resource $resource, FieldAt $at, array $held, ?BoundAction $action, array &$stored, array &$taken, ?Document $document = null): array
    {
        $field = $at->field;
        if (! $field instanceof HoldsFiles) {
            return [[], []];
        }
        $paths = $names = $files = [];
        foreach ($field->filesIn($at->value) as $file) {
            if (array_key_exists($file, $held)) {
                [$paths[$file], $names[$file]] = [$file, $held[$file]];

                continue;
            }
            $upload = $this->uploads->waiting($file, Uploads::target($resource->path(), $at->place, $action), $document)
                ?? throw ValidationException::withMessages([$at->path => $this->refusal($field)]);
            $content = $upload->file();
            $path = FileName::stored($field->directoryOfFiles(), $content, $field->nameFor($upload->name));
            $stored[] = [$field->storage(), $path];
            if ($field->storage()->disk()->putFileAs(dirname($path) === '.' ? '' : dirname($path), $content, basename($path), $field->storage()->visibility()) === false) {
                throw new RuntimeException("A file could not be written to the disk [{$field->storage()->name()}].");
            }
            [$paths[$file], $names[$path]] = [$path, $upload->name];
            $taken[$file] = $upload;
            $files[$file] = [$path, $field->storage()->isPublic() ? $field->storage()->disk()->url($path) : null];
        }
        $values = [$field->name() => $field->withFiles($at->value, $paths)];
        if ($field instanceof FileUpload && $field->names !== null) {
            $values[$field->names->name()] = $field->isList() ? array_filter($names, is_string(...)) : array_values($names)[0] ?? null;
        }

        return [$values, $files];
    }

    /** @param list<array{FileStorage, string}> $stored */
    private static function discard(array $stored): void
    {
        foreach ($stored as [$storage, $path]) {
            rescue(fn () => $storage->disk()->delete($path));
        }
    }

    /** @param array<WaitingUpload> $taken */
    private static function release(array $taken): void
    {
        foreach ($taken as $upload) {
            rescue(fn () => $upload->delete());
        }
    }

    /**
     * Call it in the transaction that deletes the record, while its attributes are there.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public function delete(Resource $resource, Model $record): void
    {
        // A relation manager's form and the related resource's may each hold files that the other leaves out.
        $fields = ($resource instanceof ManagedResource ? $resource->related : $resource)->resolveForm()->fields;
        if ($resource instanceof ManagedResource) {
            $names = array_map(fn (Field $field): string => $field->name(), $fields);
            $fields = [...$fields, ...array_filter($resource->resolveForm()->fields, fn (Field $field): bool => ! in_array($field->name(), $names, true))];
        }
        $held = $this->held($fields, $record);
        StoredRecord::connection($resource, $record)->afterCommit(function () use ($resource, $record, $fields, $held): void {
            $left = [];
            foreach (FormTree::declared($fields) as $place => $field) {
                if ($field instanceof HoldsFiles && ! $field->keepsFilesOfDeletedRecord) {
                    $left[$place] = $this->forget($resource, $field, $held[$place] ?? []);
                }
            }
            $left = array_filter($left);
            if ($left !== []) {
                Dispatch::event(new FilesNotDeleted($this->panel->id, ManagedResource::classOf($resource), $record, Auth::id(), $left));
            }
        });
    }

    /**
     * Deletes the files that the field stored and that no record holds any more. One in the trash still holds its own.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<string>  $paths
     * @return list<string> Those that the disk kept, or that a look-up failed for.
     */
    private function forget(Resource $resource, HoldsFiles $field, array $paths): array
    {
        $left = [];
        foreach ($paths as $path) {
            // A look-up that fails keeps the file.
            if (FileName::isStored($field->directoryOfFiles(), $path)
                && ! rescue(fn (): bool => $this->isHeld($resource, $field->storage(), FileName::token($field->directoryOfFiles(), $path)) || $field->storage()->disk()->delete($path), false)) {
                $left[] = $path;
            }
        }

        return $left;
    }

    /**
     * Any record of the panel's, another tenant's too, since a host may copy a path from one to another. A relation manager's
     * form may hold files that no resource's does.
     *
     * @param  \Halogen\Resource<Model>  $written
     */
    private function isHeld(Resource $written, FileStorage $storage, string $token): bool
    {
        foreach ([...$this->resources->all(), $written] as $resource) {
            if ($resource->recordStore() !== null) {
                continue;
            }
            foreach ($this->columnsOfFiles($resource->resolveForm()->fields, $storage) as [$model, $column]) {
                $record = new $model;
                if ($record->newQueryWithoutScopes()->whereLike($record->qualifyColumn($column), "%{$token}%", caseSensitive: true)->exists()) {
                    return true;
                }
            }
        }

        return false;
    }

    /**
     * The columns that hold a disk's files. A list in a column holds its items' there too.
     *
     * @param  list<Field>  $fields
     * @return list<array{class-string<Model>, string}>
     */
    private function columnsOfFiles(array $fields, FileStorage $storage): array
    {
        $columns = [];
        foreach ($fields as $field) {
            $inner = $field instanceof ListField ? array_merge([], ...array_map(fn (ItemForm $form): array => $form->form->fields, $field->itemForms())) : [];
            if ($field instanceof ListField && ! $field->isJson()) {
                $columns = [...$columns, ...$this->columnsOfFiles($inner, $storage)];

                continue;
            }
            $holds = fn (Field $one): bool => $one instanceof HoldsFiles && $one->storage()->name() === $storage->name();
            $model = $field->column->model();
            if (is_a($model, Model::class, true) && ($holds($field) || array_any(iterator_to_array(FormTree::declared($inner)), $holds))) {
                $columns[] = [$model, $field->name()];
            }
        }

        return $columns;
    }

    /**
     * @param  list<Field>  $fields
     * @return array<string, array<string, string|null>> The name of each file by its path, by the field's place.
     */
    private function namesHeld(array $fields, ?Model $record): array
    {
        $values = $record?->exists === true
            ? $this->related->stored($record, $fields)
            : array_merge([], ...array_map(fn (Field $field): array => $field->defaults(), $fields));
        $held = [];
        foreach (FormTree::values($fields, $values, isWhole: true) as $at) {
            if ($at->field instanceof HoldsFiles) {
                $paths = $at->field->filesIn($at->value);
                $names = $at->field instanceof FileUpload && $at->field->names !== null ? self::namesOf($at->values[$at->field->names->name()] ?? null, $paths) : [];
                $held[$at->place] = ($held[$at->place] ?? []) + array_combine($paths, array_map(fn (string $path): ?string => $names[$path] ?? null, $paths));
            }
        }

        return $held;
    }

    /**
     * @param  list<Field>  $fields
     * @param  array<string, mixed>  $values
     * @return array<string, list<string>> By the field's place.
     */
    private static function filesOf(array $fields, array $values): array
    {
        $files = [];
        foreach (FormTree::values($fields, $values, isWhole: true) as $at) {
            if ($at->field instanceof HoldsFiles) {
                $files[$at->place] = [...$files[$at->place] ?? [], ...$at->field->filesIn($at->value)];
            }
        }

        return $files;
    }

    private function refusal(Field $field): string
    {
        return Catalog::current()->message('validation.in', ['attribute' => $field->attribute()]);
    }

    /**
     * The names that the record keeps of its files. The files of a list have theirs by path.
     *
     * @param  list<string>  $paths
     * @return array<string, string>
     */
    public static function namesOf(mixed $names, array $paths): array
    {
        $names = $names instanceof Arrayable ? $names->toArray() : $names;
        if (is_string($names)) {
            return $paths === [] ? [] : [$paths[0] => $names];
        }

        /** @var array<string, string> */
        return is_array($names) ? array_filter($names, is_string(...)) : [];
    }
}
