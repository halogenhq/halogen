<?php

declare(strict_types=1);

namespace Docs\Tenancy\Pages;

// #region users-and-access/tenant-pages/3
use App\Models\Store;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\FormPage;
use Halogen\Notification;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Tenancy\ReservedSlug;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\DB;

/** @extends FormPage<RegisterStoreData> */
final class RegisterStorePage extends FormPage
{
    protected string $data = RegisterStoreData::class;

    public function __construct(private readonly CurrentTenant $current) {}

    public function slug(): string
    {
        return 'new';
    }

    public function title(): string
    {
        return 'Open a store';
    }

    public function ability(): string
    {
        return 'create-store';
    }

    public function form(Columns $data): Form
    {
        return Form::make([
            TextInput::make($data->name)->required()->maxLength(255),
            TextInput::make($data->slug)
                ->required()
                ->regex('^[a-z0-9]+(?:-[a-z0-9]+)*$')
                ->maxLength(255)
                ->uniqueIn((new Columns(Store::class))->slug)
                ->rules([new ReservedSlug]),
        ]);
    }

    public function submit(Input $data): ?Notification
    {
        DB::transaction(function () use ($data): void {
            $store = Store::query()->forceCreate(['name' => $data->name, 'slug' => $data->slug]);
            $store->users()->attach(Auth::user());
        });

        return null;
    }

    public function redirectUrl(Input $data): string
    {
        return $this->current->url(Store::query()->where('slug', $data->slug)->sole());
    }
}
// #endregion users-and-access/tenant-pages/3
