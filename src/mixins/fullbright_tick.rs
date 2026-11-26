fn fullbright_hook(game: &mut Game<'_>) {
    if mod_crystal_visuals::is_fullbright_enabled()
        && let Some(r) = game.renderer.as_mut()
    {
        r.fullbright = true;
    }
}
