# Aide guidée sur un exercice

1. L’élève décrit sa démarche dans l’exercice. L’application sauvegarde le document puis prépare localement un aperçu de l’énoncé et de la démarche. Le brouillon, les documents liés et les comptes scolaires restent hors de la demande.
2. Rust relit le document et son statut privé (par défaut). Il calcule les destinataires selon le routage, vérifie les adresses locales et exclut les CLI et services distants pour un document privé. Un service installé sur le Mac doit lui-même utiliser un modèle hors ligne.
3. L’élève choisit un seul destinataire dans cet ordre et confirme l’envoi. Le moteur recalcule et compare l’aperçu avant de libérer le verrou et de lancer la requête. Chaque secours demande son propre accord.
4. Le fournisseur reçoit les données délimitées et une consigne de tutorat sans solution. Un seul appel produit trois indices JSON gradués, dévoilés un à un et conservés en mémoire pendant la séance. Une réponse vide ou mal formée déclenche une erreur. La qualité pédagogique reste à vérifier avec un modèle réel.
