<?php

use Halogen\Eloquent\UserTable;
use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('halogen_saved_views', function (Blueprint $table): void {
            $table->ulid('id')->primary();
            $table->foreignIdFor(UserTable::SavedViews->userModel(), 'user_id')->constrained()->cascadeOnDelete();
            $table->string('panel');
            $table->string('resource');
            $table->string('name');
            $table->json('state');
            $table->boolean('shared')->default(false);
            $table->boolean('is_default')->default(false);
            $table->timestamps();
            $table->index(['panel', 'resource', 'user_id']);
        });
    }

    public function down(): void
    {
        Schema::dropIfExists('halogen_saved_views');
    }
};
