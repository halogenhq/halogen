<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum PageComponent: string
{
    case AuthLogin = 'Halogen/Auth/Login';
    case AuthRequestPasswordReset = 'Halogen/Auth/RequestPasswordReset';
    case AuthResetPassword = 'Halogen/Auth/ResetPassword';
    case AuthRegister = 'Halogen/Auth/Register';
    case AuthEmailVerificationPrompt = 'Halogen/Auth/EmailVerificationPrompt';
    case AuthMultiFactorChallenge = 'Halogen/Auth/MultiFactorChallenge';
    case AuthSetUpRequiredMultiFactorAuthentication = 'Halogen/Auth/SetUpRequiredMultiFactorAuthentication';
    case AuthConfirmPassword = 'Halogen/Auth/ConfirmPassword';
    case Dashboard = 'Halogen/Dashboard';
    case Error = 'Halogen/Error';
    case PagesShow = 'Halogen/Pages/Show';
    case ResourcesIndex = 'Halogen/Resources/Index';
    case ResourcesCreate = 'Halogen/Resources/Create';
    case ResourcesEdit = 'Halogen/Resources/Edit';
    case ResourcesView = 'Halogen/Resources/View';
    case ResourcesRelated = 'Halogen/Resources/Related';
    case ActivityIndex = 'Halogen/Activity/Index';
    case OAuthAuthorize = 'Halogen/OAuth/Authorize';
    case ScreensIndex = 'Halogen/Screens/Index';
    case ScreensShow = 'Halogen/Screens/Show';
}
