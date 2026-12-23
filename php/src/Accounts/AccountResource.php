<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Http\NoRecord;
use Halogen\PanelDefinition;
use Halogen\Resource;
use Halogen\Table\Table;
use Illuminate\Contracts\Container\Container;
use Illuminate\Database\Eloquent\Model;

/**
 * An account page to what reads the forms of resources.
 *
 * @internal
 *
 * @extends \Halogen\Resource<Model>
 */
final class AccountResource extends Resource
{
    protected string $model = NoRecord::class;

    /** @param AccountPage<covariant Input> $page */
    public function __construct(public readonly AccountPage $page) {}

    /** @return list<self> */
    public static function of(PanelDefinition $panel, Container $container): array
    {
        return array_map(function (string $class) use ($container): self {
            /** @var AccountPage<Input> $page */
            $page = $container->make($class);

            return new self($page);
        }, $panel->accounts->pages());
    }

    public function form(Columns $columns): Form
    {
        return $this->page->resolveForm();
    }

    public function table(Columns $columns): Table
    {
        return Table::make([]);
    }
}
