// tests de la validation des chemins reçus du pair (S2 de la revue)
//
// je vérifie que safe_join n'accepte que des chemins strictement relatifs,
// sans composant `..`, sans racine et sans syntaxe Windows, et qu'il construit
// bien un chemin sous le dossier de réception.

use std::path::Path;

use toole_core::transfer::safe_join;

#[test]
fn should_accepter_un_chemin_relatif_simple() {
    let base = Path::new("/tmp/toole/recu");
    let out = safe_join(base, "dossier/sous/fichier.txt").unwrap();
    assert_eq!(out, base.join("dossier/sous/fichier.txt"));
}

#[test]
fn should_refuser_une_traversee_de_repertoire() {
    let base = Path::new("/tmp/toole/recu");
    for rel in ["../x", "a/../../x", "..", "a/..", "./x"] {
        assert!(
            safe_join(base, rel).is_err(),
            "le chemin {rel:?} doit etre refuse"
        );
    }
}

#[test]
fn should_refuser_un_chemin_absolu() {
    let base = Path::new("/tmp/toole/recu");
    for rel in ["/etc/passwd", "/tmp/x", "C:\\Windows\\x", "C:/Windows/x"] {
        assert!(
            safe_join(base, rel).is_err(),
            "le chemin {rel:?} doit etre refuse"
        );
    }
}

#[test]
fn should_refuser_les_flux_ntfs_et_les_chemins_vides() {
    let base = Path::new("/tmp/toole/recu");
    for rel in ["fichier:flux", "", "   "] {
        assert!(
            safe_join(base, rel).is_err(),
            "le chemin {rel:?} doit etre refuse"
        );
    }
}
