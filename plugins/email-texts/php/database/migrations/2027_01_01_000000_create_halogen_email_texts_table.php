<?php

declare(strict_types=1);

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('halogen_email_texts', function (Blueprint $table): void {
            $table->id();
            $table->string('email');
            // The key of the texts' tenant, or '' for the application's, since a unique index takes no null as equal to another.
            $table->string('tenant')->default('');
            $table->string('locale', 35);
            $table->text('subject');
            $table->mediumText('body');
            $table->unsignedBigInteger('revision')->default(1);
            $table->timestamps();
            $table->unique(['tenant', 'email', 'locale']);
        });
    }

    public function down(): void
    {
        Schema::dropIfExists('halogen_email_texts');
    }
};
