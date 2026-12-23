<?php

declare(strict_types=1);

namespace Docs\Languages;

// #region panels/languages/preferred-locale
use Illuminate\Contracts\Translation\HasLocalePreference;
use Illuminate\Foundation\Auth\User as Authenticatable;
use Illuminate\Notifications\Notifiable;

class User extends Authenticatable implements HasLocalePreference
{
    use Notifiable;

    public function preferredLocale(): ?string
    {
        return $this->locale;
    }
}
// #endregion panels/languages/preferred-locale
