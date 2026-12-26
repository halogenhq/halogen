<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\I18n\PanelTranslator;
use Illuminate\Container\Attributes\Scoped;
use Illuminate\Contracts\Validation\Factory;
use Illuminate\Contracts\Validation\Validator;
use Illuminate\Validation\Validator as LaravelValidator;

/**
 * Laravel's validator, with the panel's messages.
 *
 * @internal
 */
#[Scoped]
final readonly class PanelValidator
{
    public function __construct(private Factory $factory) {}

    /**
     * @param  array<mixed>  $data
     * @param  array<string, mixed>  $rules
     * @param  array<string, string>  $messages
     * @param  array<string, string>  $attributes
     */
    public function make(array $data, array $rules, array $messages = [], array $attributes = []): Validator
    {
        $validator = $this->factory->make($data, $rules, $messages, $attributes);
        if ($validator instanceof LaravelValidator) {
            $validator->setTranslator(new PanelTranslator($validator->getTranslator(), Catalog::current()));
        }

        return $validator;
    }
}
