<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('piers', function (Blueprint $table) {
            $table->id();
            $table->string('name');
            $table->integer('berths')->nullable();
            $table->integer('taken')->default(0);
            $table->float('depth')->nullable();
            $table->text('notes')->nullable();
            $table->timestamps();
        });
        Schema::create('boats', function (Blueprint $table) {
            $table->id();
            $table->string('name');
            $table->foreignId('pier_id')->nullable()->constrained();
            $table->foreignId('owner_id')->nullable()->constrained('users');
            $table->decimal('weight', 8, 2)->default(0);
            $table->boolean('scrapped')->default(false);
            $table->dateTime('moored_at')->nullable();
            $table->timestamps();
        });
        Schema::create('pier_user', function (Blueprint $table) {
            $table->foreignId('pier_id')->constrained();
            $table->foreignId('user_id')->constrained();
        });
    }

    public function down(): void
    {
        Schema::dropIfExists('pier_user');
        Schema::dropIfExists('boats');
        Schema::dropIfExists('piers');
    }
};
