<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Action\Input;
use Halogen\Action\InputClass;
use Halogen\Dashboard;
use Halogen\Form\Field;
use Halogen\Form\TakesBoolean;
use Illuminate\Http\Request;
use Illuminate\Support\Str;
use Illuminate\Validation\ValidationException;

/**
 * What the query string asks of a dashboard: `filters[from]=2026-12-01&filters[tags][]=3`. A field that the user doesn't
 * see, or that is locked, takes nothing from it.
 *
 * @internal
 */
final readonly class DashboardFilters
{
    public function __construct(private RecordForm $form, private PageForm $data) {}

    /**
     * The widgets get the filters' defaults where a value is refused, and the form keeps what was asked.
     *
     * @template TFilters of Input
     *
     * @param  Dashboard<TFilters>  $dashboard
     * @param  list<Field>  $fields
     * @return array{TFilters, array<string, mixed>, array<string, string>} The filters, the form's values, and the first error of each field.
     */
    public function read(Request $request, PageResource $resource, Dashboard $dashboard, array $fields): array
    {
        $sent = $this->sent($request, $fields);
        try {
            $filters = InputClass::make($dashboard->filters(), $this->form->input($resource, $fields, $sent));

            return [$filters, array_filter($this->data->shown($fields, $filters), fn (mixed $value): bool => $value !== null), []];
        } catch (ValidationException $refused) {
            $errors = [];
            foreach ($refused->errors() as $path => $messages) {
                $message = is_array($messages) ? $messages[0] ?? null : null;
                $errors += [Str::before((string) $path, '.') => is_string($message) ? $message : ''];
            }

            return [InputClass::make($dashboard->filters(), self::defaults($fields)), $sent, $errors];
        }
    }

    /**
     * @param  list<Field>  $fields
     * @return array<string, mixed>
     */
    public static function defaults(array $fields): array
    {
        return array_merge([], ...array_map(fn (Field $field): array => array_filter($field->defaults(), fn (mixed $value): bool => $value !== null), $fields));
    }

    /**
     * @param  list<Field>  $fields
     * @return array<string, mixed>
     */
    private function sent(Request $request, array $fields): array
    {
        $asked = $request->query->all()['filters'] ?? [];

        return self::typed(is_array($asked) ? $asked : [], $fields);
    }

    /**
     * What a form would send for the texts of a query string.
     *
     * @param  array<mixed>  $asked
     * @param  list<Field>  $fields
     * @return array<string, mixed>
     */
    public static function typed(array $asked, array $fields): array
    {
        $sent = [];
        foreach ($fields as $field) {
            $value = $asked[$field->name()] ?? null;
            if ($value !== null && $value !== '') {
                $isOn = in_array(TakesBoolean::class, class_uses_recursive($field), true) && is_string($value) ? filter_var($value, FILTER_VALIDATE_BOOLEAN, FILTER_NULL_ON_FAILURE) : null;
                $sent[$field->name()] = $isOn ?? $value;
            }
        }

        return $sent;
    }
}
