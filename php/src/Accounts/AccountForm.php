<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Halogen\Action\Input;
use Halogen\Action\InputClass;
use Halogen\Form\Field;
use Halogen\Http\RecordForm;
use Halogen\Http\ResourceAccess;
use Halogen\PanelDefinition;
use Halogen\Schema\Form as Schema;
use Illuminate\Contracts\Container\Container;
use LogicException;
use SensitiveParameter;

/**
 * The form of an account page: what the browser draws, and what it sent.
 *
 * @internal
 */
final readonly class AccountForm
{
    public function __construct(private Container $container, private RecordForm $form, private ResourceAccess $access, private PanelDefinition $panel) {}

    /**
     * @template TPage of AccountPage<*>
     *
     * @param  class-string<TPage>|null  $page
     * @return TPage
     */
    public function page(?string $page): AccountPage
    {
        /** @var TPage */
        return $this->container->make($page ?? throw new LogicException('The panel has no such page.'));
    }

    /** @param AccountPage<*> $page */
    public function schema(AccountPage $page): Schema
    {
        $resource = self::resource($page);
        $form = $page->resolveForm();

        return $form->toSchema($this->access->form($resource, $this->fields($page), null));
    }

    /**
     * @template TData of Input
     *
     * @param  AccountPage<TData>  $page
     * @param  array<mixed>  $sent
     * @param  array<string, string>  $checked  The values of the fields that the panel checked itself.
     * @return TData
     */
    public function data(AccountPage $page, #[SensitiveParameter] array $sent, #[SensitiveParameter] array $checked = []): Input
    {
        $resource = self::resource($page);
        $fields = array_values(array_filter($this->fields($page), fn (Field $field): bool => ! array_key_exists($field->name(), $checked)));

        $values = [...$this->form->input($resource, $fields, $sent), ...$checked];

        return InputClass::make($page->data(), $page instanceof Login ? [...$values, 'login' => $values[$this->panel->accounts->loginField] ?? null] : $values);
    }

    /**
     * @param  AccountPage<*>  $page
     * @return list<Field>
     */
    private function fields(AccountPage $page): array
    {
        // A remembered login would outlast the panel's limit.
        $remembers = ! $page instanceof Login || $this->panel->accounts->idleSeconds === null;

        return array_values(array_filter($this->form->fields(self::resource($page), null), fn (Field $field): bool => $remembers || $field->name() !== 'remember'));
    }

    /** @param AccountPage<*> $page */
    private static function resource(AccountPage $page): AccountResource
    {
        /** @var AccountPage<Input> $page */
        return new AccountResource($page);
    }
}
