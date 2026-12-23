<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Wire;

use Halogen\Api\ApiAccess;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Models\User;
use Halogen\Tests\Fixtures\Plugins\Redirects;

/**
 * What a plugin opens to the API, under the slug that the plugin's own settings give.
 *
 * @extends \Halogen\Resource<User>
 */
final class FeedReaderResource extends Resource
{
    protected string $model = User::class;

    public function __construct(private readonly Redirects $plugin) {}

    public function slug(): string
    {
        return "{$this->plugin->id()}-readers";
    }

    public function form(Columns $user): Form
    {
        return Form::make([TextInput::make($user->name)->required()]);
    }

    public function table(Columns $user): Table
    {
        return Table::make([TextColumn::make($user->name)]);
    }

    public function api(Columns $user): ApiAccess
    {
        return ApiAccess::read();
    }
}
