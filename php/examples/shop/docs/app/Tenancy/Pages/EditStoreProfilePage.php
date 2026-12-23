<?php

declare(strict_types=1);

namespace Docs\Tenancy\Pages;

// #region users-and-access/tenant-pages/5
use App\Models\Store;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\FormPage;
use Halogen\Notification;
use Halogen\Tenancy\CurrentTenant;
use LogicException;

/** @extends FormPage<EditStoreProfileData> */
final class EditStoreProfilePage extends FormPage
{
    protected string $data = EditStoreProfileData::class;

    public function __construct(private readonly CurrentTenant $current) {}

    public function slug(): string
    {
        return 'store';
    }

    public function title(): string
    {
        return 'Store profile';
    }

    public function ability(): string
    {
        return 'update-store';
    }

    public function form(Columns $data): Form
    {
        return Form::make([
            TextInput::make($data->name)->required()->maxLength(255),
        ]);
    }

    public function mount(): EditStoreProfileData
    {
        return new EditStoreProfileData(name: $this->store()->name);
    }

    public function submit(Input $data): ?Notification
    {
        $this->store()->forceFill(['name' => $data->name])->save();

        return null;
    }

    private function store(): Store
    {
        $store = $this->current->get();

        return $store instanceof Store ? $store : throw new LogicException('The page belongs to a store.');
    }
}
// #endregion users-and-access/tenant-pages/5
