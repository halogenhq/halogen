<?php

declare(strict_types=1);

namespace Halogen\Settings;

use Halogen\Action\Input;
use Halogen\Action\InputClass;
use Halogen\Form\Field;
use Halogen\FormPage;
use Halogen\Notification;
use Illuminate\Support\Facades\DB;
use Illuminate\Validation\ValidationException;
use LogicException;
use Spatie\LaravelSettings\Settings;
use Spatie\LaravelSettings\SettingsRepositories\DatabaseSettingsRepository;
use Spatie\LaravelSettings\Support\Crypto;
use Spatie\LaravelSettings\Support\SettingsCacheFactory;

/**
 * Edits a settings class of laravel-settings, which implements `Input`:
 *
 *     final class PaymentsPage extends SettingsPage
 *     {
 *         protected string $data = PaymentSettings::class;
 *
 *         public function ability(): string { return 'viewPayments'; }
 *
 *         public function submitAbility(): string { return 'managePayments'; }
 *
 *         public function form(Columns $settings): Form
 *         {
 *             return Form::make([
 *                 TextInput::make($settings->provider)->required(),
 *                 TextInput::make($settings->api_key)->password(),
 *             ]);
 *         }
 *     }
 *
 * @template TSettings of Settings&Input
 *
 * @extends FormPage<TSettings>
 */
abstract class SettingsPage extends FormPage
{
    /**
     * As the repository holds them, whatever the cache keeps.
     *
     * @return TSettings
     */
    public function mount(): Settings&Input
    {
        $settings = $this->read();
        $this->checkSecrets($settings);

        return $settings;
    }

    /** Reads the group's rows locked. A repository of another kind locks nothing. */
    public function version(): string
    {
        $settings = new $this->data;
        $repository = $settings->getRepository();
        $group = $settings::group();
        $payloads = $repository instanceof DatabaseSettingsRepository
            ? $repository->getBuilder()->where('group', $group)->lockForUpdate()->pluck('payload', 'name')->all()
            : $repository->getPropertiesInGroup($group);
        ksort($payloads);

        // Keyed, since the browser gets it and some of the values are not for it.
        return substr(hash_hmac('sha256', serialize($payloads), config()->string('app.key')), 0, 32);
    }

    /** @param TSettings $data */
    public function submit(Input $data): ?Notification
    {
        $this->checkLocks($data);
        $this->addMissing($data);
        $this->keepCache($data);
        $data->save();
        // The rest of the request, such as a listener of `PageSaved`, resolves what was saved.
        app()->forgetInstance($data::class);

        return null;
    }

    /** @return TSettings */
    private function read(): Settings&Input
    {
        $settings = new $this->data;
        $settings->refresh();

        return $settings;
    }

    /** @param TSettings $settings */
    private function checkSecrets(Settings&Input $settings): void
    {
        $form = $this->resolveForm();
        foreach ([...$form->fields, ...$form->entries()] as $shown) {
            if ($settings->settingsConfig()->isEncrypted($shown->name()) && ! ($shown instanceof Field && $shown->isWriteOnly())) {
                throw new LogicException(static::class." shows [{$shown->name()}], which {$this->data} encrypts. Use a TextInput with password(), or leave it out.");
            }
        }
    }

    /**
     * laravel-settings leaves a locked property as it is and says nothing.
     *
     * @param  TSettings  $data
     */
    private function checkLocks(Settings&Input $data): void
    {
        $stored = $this->read();
        $plain = fn (Settings $settings, string $name): string => json_encode(InputClass::wire($settings->{$name}), JSON_THROW_ON_ERROR);
        $errors = [];
        foreach ($data->getLockedProperties() as $name) {
            if ($data->settingsConfig()->getReflectedProperties()->has($name) && $plain($stored, $name) !== $plain($data, $name)) {
                $errors[$name] = __('This setting is locked.');
            }
        }
        if ($errors !== []) {
            throw ValidationException::withMessages($errors);
        }
    }

    /**
     * laravel-settings saves only the properties that a settings migration added. This adds one that had its default so far.
     *
     * @param  TSettings  $data
     */
    private function addMissing(Settings&Input $data): void
    {
        $config = $data->settingsConfig();
        $stored = $config->getRepository()->getPropertiesInGroup($config->getGroup());
        foreach ($config->getReflectedProperties()->diffKeys($stored)->keys() as $name) {
            $value = $data->{$name};
            $value = $config->getCast($name)?->set($value) ?? $value;
            $config->getRepository()->createProperty($config->getGroup(), $name, $config->isEncrypted($name) ? Crypto::encrypt($value) : $value);
        }
        $config->resetDefaultValueLoadedProperties();
    }

    /**
     * laravel-settings caches a save at once. The page saves in a transaction, so one that rolls back caches the stored values
     * again.
     *
     * @param  TSettings  $data
     */
    private function keepCache(Settings&Input $data): void
    {
        $cache = app(SettingsCacheFactory::class)->build($data::repository());
        if ($cache->isEnabled()) {
            DB::afterRollBack(fn () => rescue(fn () => $cache->put($this->read())));
        }
    }
}
