<?php

declare(strict_types=1);

namespace Halogen\Ai\Tools;

use Halogen\ActivityLog\ActivityRecorder;
use Halogen\Ai\ProgramOperation;
use Halogen\Form\Field;
use Halogen\Form\ListField;
use Halogen\Records\Exposed;
use Halogen\Records\ProgramRecords;
use Halogen\Schema\Absent;
use Halogen\Schema\EditSuggestion;
use Halogen\Schema\EditSuggestions;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Arr;
use Illuminate\Validation\ValidationException;

/**
 * The form that the user is editing, whose values only their browser has. Nothing here saves them.
 *
 * @internal
 */
final readonly class FormTools
{
    public function __construct(private Reach $reach, private ProgramRecords $records) {}

    /**
     * The values that a write of the program's takes, without a secret.
     *
     * @param  array<string, mixed>  $values
     * @return array<string, mixed>
     */
    public function values(string $slug, ?string $key, ?string $parent, array $values): array
    {
        [, , $fields] = $this->open($slug, $key, $parent);
        $kept = [];
        foreach (array_intersect_key($fields, $values) as $name => $field) {
            if (! $field->isWriteOnly()) {
                $kept[$name] = ActivityRecorder::withoutSecrets($field instanceof ListField ? $field : null, $values[$name]);
            }
        }

        return $kept;
    }

    /**
     * Checks each suggested value as the form's input, beside the values that the form holds.
     *
     * @param  array<string, mixed>  $values
     * @param  array<string, mixed>  $suggested  By the field's name, or by the path of an item's, such as `chapters.2.title`.
     */
    public function suggest(string $slug, ?string $key, ?string $parent, array $values, array $suggested): EditSuggestions
    {
        [$at, $record, $fields] = $this->open($slug, $key, $parent);
        $input = array_intersect_key($values, $fields);
        $refused = $suggestions = [];
        foreach ($suggested as $path => $value) {
            [$name] = explode('.', $path);
            $holder = str_contains($path, '.') ? Arr::get($input, substr($path, 0, (int) strrpos($path, '.'))) : $input;
            if (! isset($fields[$name])) {
                $refused[$path] = "`{$name}` isn't a field that the user may fill.";
            } elseif (! is_array($holder) || $holder !== $input && array_is_list($holder)) {
                $refused[$path] = "`{$path}` isn't an item of the user's form.";
            } else {
                Arr::set($input, $path, $value);
                $suggestions[] = new EditSuggestion($path, $fields[$name]->resolvedLabel(), $value);
            }
        }
        if ($refused !== []) {
            throw ToolError::ofInput(ValidationException::withMessages($refused), 'suggestions');
        }
        /** @var array<string, mixed> $input */
        try {
            $this->records->checkValues($at, $record, $input, array_keys($suggested));
        } catch (ValidationException $invalid) {
            throw ToolError::ofInput($invalid, 'suggestions');
        }

        return new EditSuggestions($slug, $suggestions, $key ?? Absent::Property);
    }

    /** @return array{Exposed, Model|null, array<string, Field>} */
    private function open(string $slug, ?string $key, ?string $parent): array
    {
        $names = ['resource' => $slug, ...($parent === null ? [] : ['parent' => $parent])];
        $at = $key === null
            ? $this->reach->target(Arguments::of(Tool::ListRecords, $names), ProgramOperation::Create)
            : $this->reach->target(Arguments::of(Tool::GetRecord, [...$names, 'key' => $key]), ProgramOperation::Update);
        $record = $key === null ? null : $this->records->find($at, $key);
        [$at, $fields] = $this->records->formOf($at, $record);

        return [$at, $record, $fields];
    }
}
