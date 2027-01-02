<?php

use Halogen\Eloquent\UserTable;
use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('halogen_dashboard_layouts', function (Blueprint $table): void {
            $table->ulid('id')->primary();
            $table->foreignIdFor(UserTable::DashboardLayouts->userModel(), 'user_id')->constrained()->cascadeOnDelete();
            $table->string('panel');
            $table->string('dashboard');
            $table->json('widgets');
            $table->timestamps();
            $table->unique(['user_id', 'panel', 'dashboard']);
        });
    }

    public function down(): void
    {
        Schema::dropIfExists('halogen_dashboard_layouts');
    }
};
